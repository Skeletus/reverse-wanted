# Matched offscreen comparisons. Both binaries must support the same
# ROCKPORT_CAPTURE_VIEW and numeric ROCKPORT_CAPTURE_SITE controls.
param(
    [Parameter(Mandatory)][string]$OutputDir,
    [string]$Reference,
    [string]$Executable = 'target/debug/examples/graphics.exe'
)
$ErrorActionPreference = 'Stop'
$builds = [ordered]@{}
if ($Reference) { $builds.before = $Reference }
$builds.after = $Executable
$locations = [ordered]@{
    junction = @('2855 48.65 -2769.8 0.34', '2863.1 49.3 -2704.6 2869.8 49.6 -2709.4', '15.5')
    tunnel = @('highway4-east', '444 208 -1931 416 217 -1900', '15')
    highlands = @('highlands', '1547 234 -4432 1577 246 -4418', '15.8')
    golf = @('2051.7 133.5 -2808.3 -3.03', '2050 135.7 -2818 2075 142 -2829', '13')
    night = @('2855 48.65 -2769.8 0.34', '2863.1 49.3 -2704.6 2869.8 49.6 -2709.4', '20.5')
}

function Get-TerrainMetric([string]$Report, [string]$Pattern) {
    if ($Report -match $Pattern) { return $Matches[1] }
    throw "Missing metric $Pattern"
}

$previous = @{}
foreach ($key in 'SITE','VIEW','QUALITY','HOUR') {
    $previous[$key] = [Environment]::GetEnvironmentVariable("ROCKPORT_CAPTURE_$key")
}
try {
    $env:ROCKPORT_CAPTURE_QUALITY = 'balanced'
    $rows = foreach ($name in $locations.Keys) {
        $env:ROCKPORT_CAPTURE_SITE, $env:ROCKPORT_CAPTURE_VIEW, $env:ROCKPORT_CAPTURE_HOUR = $locations[$name]
        $baseline = $null
        foreach ($build in $builds.Keys) {
            $dir = Join-Path $OutputDir "$build/$name"
            Write-Host "Rendering $name ($build)"
            & "$PSScriptRoot/environment-memory.ps1" -OutputDir $dir -Executable $builds[$build] | Out-Host
            $camera = Get-Content "$dir/street.txt" -Raw
            $stream = Get-Content "$dir/street-streaming.txt" -Raw
            $vehicle = Get-Content "$dir/street-vehicle.txt" -Raw
            $pose = @(
                Get-TerrainMetric $camera '(View-projection[^\r\n]+)'
                Get-TerrainMetric $stream '(Sector IDs[^\r\n]+)'
                Get-TerrainMetric $vehicle '(position=.+?,yaw=.+?),'
            ) -join "`n"
            if ($baseline -and $pose -cne $baseline) { throw "Unmatched cameras, sectors or vehicle poses at $name" }
            $baseline = $pose
            $gpu = Get-Content "$dir/street-gpu.txt" -Raw
            $latency = Get-Content "$dir/street-latency.txt" -Raw
            $render = Get-Content "$dir/street-render.txt" -Raw
            $memory = Import-Csv "$dir/gpu-memory.csv"
            $dedicated = $memory | Measure-Object DedicatedMiB -Average -Maximum
            $shared = $memory | Measure-Object SharedMiB -Average
            [pscustomobject]@{
                View = $name
                Build = $build
                Hour = $env:ROCKPORT_CAPTURE_HOUR
                Frames = Get-TerrainMetric $gpu 'frames=(\d+)'
                Triangles = Get-TerrainMetric $render 'Visible triangles: (\d+)'
                Instances = if ($build -eq 'before') { 0 } else { Get-TerrainMetric $render 'Outcrop instances: (\d+)' }
                InstanceTriangles = if ($build -eq 'before') { 0 } else { Get-TerrainMetric $render 'Outcrop triangles: (\d+)' }
                InstanceDraws = if ($build -eq 'before') { 0 } else { Get-TerrainMetric $render 'Outcrop draws: (\d+)' }
                GPUms = Get-TerrainMetric $gpu 'mean_ms=([\d.]+)'
                GPUmedian = Get-TerrainMetric $gpu 'median_ms=([\d.]+)'
                GPUp95 = Get-TerrainMetric $gpu 'p95_ms=([\d.]+)'
                FPS = Get-TerrainMetric $latency 'fps=([\d.]+)'
                FrameMs = Get-TerrainMetric $latency 'mean_ms=([\d.]+)'
                FrameP95 = Get-TerrainMetric $latency 'p95_ms=([\d.]+)'
                DedicatedMiB = [math]::Round($dedicated.Average,2)
                PeakDedicatedMiB = [math]::Round($dedicated.Maximum,2)
                SharedMiB = [math]::Round($shared.Average,2)
                Samples = $memory.Count
                StreamMiB = [math]::Round((Get-TerrainMetric $stream 'overhead\): (\d+)') / 1MB,2)
                ReadyMs = Get-TerrainMetric (Get-Content "$dir/driving-streaming-telemetry.log" -Raw) 'ready_ms=([\d.]+)'
            }
        }
    }
    $rows | Export-Csv -Path "$OutputDir/benchmarks.csv"
} finally {
    foreach ($key in $previous.Keys) {
        [Environment]::SetEnvironmentVariable("ROCKPORT_CAPTURE_$key", $previous[$key])
    }
}
