param(
    [ValidatePattern('^[A-Za-z0-9_-]+$')]
    [string]$Name = ('m12-' + (Get-Date -Format yyyyMMdd-HHmmss)),
    [switch]$Video,
    [switch]$Camera,
    [ValidateRange(0, 10000)]
    [int]$Cycles = 0
)

# Run after cargo build -p rockport-game. The debug-only tour refuses to reuse a folder.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$out = Join-Path $root "target\$Name"
if (Test-Path -LiteralPath $out) { throw "Choose a fresh capture name. $out exists." }
$exe = Join-Path $root 'target\debug\rockport-game.exe'
$oldTour = $env:ROCKPORT_QA_TOUR
$oldVideo = $env:ROCKPORT_QA_VIDEO
$oldCamera = $env:ROCKPORT_QA_CAMERA
$oldCycles = $env:ROCKPORT_QA_CYCLES
try {
    $env:ROCKPORT_QA_TOUR = $out
    $env:ROCKPORT_QA_VIDEO = if ($Video) { '1' } else { $null }
    $env:ROCKPORT_QA_CAMERA = if ($Camera) { '1' } else { $null }
    $env:ROCKPORT_QA_CYCLES = "$Cycles"
    $gpu = Get-Command nvidia-smi.exe -ErrorAction SilentlyContinue
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $app = Start-Process -FilePath $exe -WindowStyle Hidden -WorkingDirectory $root -PassThru -RedirectStandardError "$out.log"
    $samples = while (!$app.WaitForExit(1000)) {
        $app.Refresh()
        if ($app.HasExited) { break }
        $sample = [ordered]@{
            wall_seconds = [math]::Round($clock.Elapsed.TotalSeconds, 2)
            cpu_seconds = [math]::Round($app.TotalProcessorTime.TotalSeconds, 2)
            working_set_MiB = [math]::Round($app.WorkingSet64 / 1MB)
            private_MiB = [math]::Round($app.PrivateMemorySize64 / 1MB)
        }
        if ($gpu) {
            $line = & $gpu.Source --query-gpu=utilization.gpu,memory.used --format=csv,noheader,nounits | Select-Object -First 1
            if ($line -match '^(\d+),\s*(\d+)') {
                $sample.adapter_percent = $Matches[1]
                $sample.adapter_MiB = $Matches[2]
            }
        }
        [pscustomobject]$sample
    }
    if ($samples -and (Test-Path -LiteralPath $out)) {
        $samples | Export-Csv -LiteralPath "$out\samples.csv"
    }
    if ($app.ExitCode -ne 0) {
        Get-Content -LiteralPath "$root\rockport-game.log" -Tail 3 -ErrorAction SilentlyContinue
        throw "Capture failed. Check $out.log and $out\tour.log."
    }
    Get-Content -LiteralPath "$out\tour.log"
    if ($Video) {
        $ffmpeg = if ($env:ROCKPORT_FFMPEG) { $env:ROCKPORT_FFMPEG } else { 'ffmpeg.exe' }
        $encoder = if ((& $ffmpeg -hide_banner -encoders) -match 'libx264\s') { 'libx264' } else { 'h264_nvenc' }
        & $ffmpeg -hide_banner -loglevel error -f rawvideo -pixel_format rgba -video_size 1280x720 -framerate 20 -i "$out\frames\video.rgba" -c:v $encoder -b:v 8000k -pix_fmt yuv420p -movflags +faststart "$out\rockport-tour.mp4"
        if ($LASTEXITCODE -ne 0) { throw 'FFmpeg encoding failed. The raw RGBA stream is available for re-encoding.' }
    }
} finally {
    $env:ROCKPORT_QA_TOUR = $oldTour
    $env:ROCKPORT_QA_VIDEO = $oldVideo
    $env:ROCKPORT_QA_CAMERA = $oldCamera
    $env:ROCKPORT_QA_CYCLES = $oldCycles
}
