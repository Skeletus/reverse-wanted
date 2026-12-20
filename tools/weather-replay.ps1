# Build with cargo build --release --offline -p rockport-runtime --example weather_replay
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$OutputDir,
    [ValidateSet('road','tunnel','sprint','pursuit','detail','transition','auto')]
    [string[]]$Scenes = @('road','tunnel','sprint','pursuit'),
    [ValidateSet('bench','video')][string]$Mode = 'bench',
    [string]$Executable = 'target/release/examples/weather_replay.exe',
    [ValidateRange(0,1)][double]$Rain = 1,
    [ValidateRange(0,1)][double]$Wetness = 1
)
$ErrorActionPreference = 'Stop'
if (!$env:NFS_MW_ROOT) { throw 'Set NFS_MW_ROOT to the local installation.' }
if ('auto' -in $Scenes -and $Mode -ne 'bench') { throw 'Use bench mode for the two automatic cycles.' }
$gpu = Get-Command nvidia-smi -ErrorAction SilentlyContinue
$ffmpeg = if ($env:ROCKPORT_FFMPEG) { $env:ROCKPORT_FFMPEG } else { 'ffmpeg.exe' }
$oldRain = $env:ROCKPORT_CAPTURE_RAIN
$oldWet = $env:ROCKPORT_CAPTURE_WETNESS
$oldBench = $env:ROCKPORT_GRAPHICS_BENCH
$invariant = [Globalization.CultureInfo]::InvariantCulture
try {
    if ($Mode -eq 'bench') { $env:ROCKPORT_GRAPHICS_BENCH = '1' }
    foreach ($scene in $Scenes) {
        $out = Join-Path $OutputDir $scene
        if (Test-Path -LiteralPath $out) { throw "Choose a new output folder. $out already exists." }
        $env:ROCKPORT_CAPTURE_RAIN = $Rain.ToString($invariant)
        $env:ROCKPORT_CAPTURE_WETNESS = $Wetness.ToString($invariant)
        if ($scene -in 'transition','auto') {
            $env:ROCKPORT_CAPTURE_RAIN = $null
            $env:ROCKPORT_CAPTURE_WETNESS = '0'
        }
        # Let the example validate the destination against the installation first.
        $errFile = New-TemporaryFile
        $samples = [Collections.Generic.List[string]]::new()
        $samples.Add('elapsed_ms,cpu_ms,ram_bytes,private_bytes,adapter_util_pct,adapter_used_mib')
        $watch = [Diagnostics.Stopwatch]::StartNew()
        $game = Start-Process -FilePath $Executable -PassThru -WindowStyle Hidden `
            -ArgumentList ('"' + $out + '" ' + $scene + ' ' + $Mode) -RedirectStandardError $errFile.FullName
        while (!$game.HasExited) {
            if ($Mode -eq 'bench' -and (Test-Path -LiteralPath "$out/measuring")) {
                $game.Refresh()
                $elapsed = $watch.ElapsedMilliseconds
                $cpu = [long]$game.TotalProcessorTime.TotalMilliseconds
                $ram = $game.WorkingSet64
                $private = $game.PrivateMemorySize64
                $device = if ($gpu) {
                    (& $gpu -i 0 --query-gpu=utilization.gpu,memory.used --format=csv,noheader,nounits) -replace ' ', ''
                } else { ',' }
                $samples.Add("$elapsed,$cpu,$ram,$private,$device")
            }
            Start-Sleep -Milliseconds 125
        }
        $game.WaitForExit()
        if ($game.ExitCode -ne 0) {
            Get-Content -LiteralPath $errFile.FullName -Tail 32
            throw "Capture failed for $scene. See $errFile"
        }
        Move-Item -LiteralPath $errFile.FullName -Destination "$out/capture.log"
        if ($Mode -eq 'bench') {
            $samples | Set-Content "$out/resources.csv" -Encoding ascii
            if ($scene -eq 'auto') { Get-Content "$out/cycles.txt" }
            else { Get-Content "$out/sample-latency.txt" }
        } elseif ($scene -ne 'detail') {
            $sound = @()
            if (Test-Path "$out/audio.pcm") {
                $sound = @('-f','s16le','-ar','48000','-ac','2','-i',"$out/audio.pcm",'-c:a','aac','-b:a','192k')
            }
            $codec = if ((& $ffmpeg -hide_banner -encoders) -match 'libx264\s') { 'libx264' } else { 'h264_nvenc' }
            & $ffmpeg -nostdin -loglevel error -f rawvideo -pixel_format rgba -video_size 1280x720 -framerate 30 `
                -i "$out/video.rgba" @sound -c:v $codec -b:v 10M -pix_fmt yuv420p -movflags +faststart "$out/$scene.mp4"
            if ($LASTEXITCODE -ne 0) { throw "Failed to encode $scene" }
            # Discard the temporary RGBA output. Keep the smaller PCM for level checks.
            Remove-Item -LiteralPath "$out/video.rgba"
        }
    }
} finally {
    $env:ROCKPORT_CAPTURE_RAIN = $oldRain
    $env:ROCKPORT_CAPTURE_WETNESS = $oldWet
    $env:ROCKPORT_GRAPHICS_BENCH = $oldBench
}
