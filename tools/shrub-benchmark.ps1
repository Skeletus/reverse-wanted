# Fixed views in the shared offscreen driving renderer. Use a fresh directory.
param(
    [Parameter(Mandatory)][string]$OutputDir,
    [string]$Reference,
    [ValidateSet('signs','roadside','hedge','garden')][string[]]$Locations,
    [string]$Executable='target/debug/examples/graphics.exe'
)
$ErrorActionPreference = 'Stop'
$views = [ordered]@{
    signs = @('3376 87.8 -2002 -1.755','3372.92 89.05 -1997.72 3377.25 89.48 -2002.92')
    roadside = @('2070 91.2 -177 0.28','2071 90.6 -180.4 2070.9 90.37 -184')
    hedge = @('verge','641 165.96 -2645 643 165.46 -2648')
    garden = @('339 179.3 -2835 -1.3','358 185.6 -2907.3 361.5 183.6 -2912.8')
}
$bins=[ordered]@{}
if ($Reference) { $bins.before=$Reference }
$bins.after=$Executable

function Read-PlantMeasure([string]$file, [string]$pattern) {
    if ((Get-Content -LiteralPath $file -Raw) -match $pattern) { return $Matches[1] }
    throw "Missing $pattern in $file"
}

$previous=@{}
foreach ($key in 'SITE','VIEW','HOUR','QUALITY') {
    $previous[$key]=[Environment]::GetEnvironmentVariable("ROCKPORT_CAPTURE_$key")
}
try {
    $env:ROCKPORT_CAPTURE_QUALITY='balanced'
    $env:ROCKPORT_CAPTURE_HOUR='15.5'
    $rows=foreach ($view in $views.Keys) {
        if ($Locations -and $view -notin $Locations) { continue }
        $env:ROCKPORT_CAPTURE_SITE,$env:ROCKPORT_CAPTURE_VIEW=$views[$view]
        $base=$null
        foreach ($build in $bins.Keys) {
            $dir=Join-Path $OutputDir "$build/$view"
            Write-Host "$build $view"
            & "$PSScriptRoot/environment-memory.ps1" -OutputDir $dir -Executable $bins[$build] | Out-Host
            $pose=@(
                Read-PlantMeasure "$dir/street.txt" '(View-projection[^\r\n]+)'
                Read-PlantMeasure "$dir/street-streaming.txt" '(Sector IDs[^\r\n]+)'
                Read-PlantMeasure "$dir/street-vehicle.txt" '(position=.+?,yaw=.+?),'
            ) -join '|'
            if ($base -and $base -cne $pose) { throw "Camera, pose or residency changed for $view" }
            $base=$pose
            $counts=(Read-PlantMeasure "$dir/street-cover.txt" '=\[([\d, ]+)\]') -split ', '
            $gpu="$dir/street-gpu.txt"
            $frame="$dir/street-latency.txt"
            $dedicated=Import-Csv "$dir/gpu-memory.csv" | Measure-Object DedicatedMiB -Average
            [pscustomobject]@{
                View=$view
                Build=$build
                Near=$counts[3]
                Mid=$counts[4]
                Far=$counts[5]
                GPUms=Read-PlantMeasure $gpu 'mean_ms=([\d.]+)'
                GPUMedian=Read-PlantMeasure $gpu 'median_ms=([\d.]+)'
                GPUp95=Read-PlantMeasure $gpu 'p95_ms=([\d.]+)'
                Frames=Read-PlantMeasure $gpu 'frames=(\d+)'
                CPUencodeMs=Read-PlantMeasure "$dir/street-cpu.txt" 'encode_ms=([\d.]+)'
                FrameMs=Read-PlantMeasure $frame 'mean_ms=([\d.]+)'
                FrameP95=Read-PlantMeasure $frame 'p95_ms=([\d.]+)'
                FPS=Read-PlantMeasure $frame 'fps=([\d.]+)'
                DedicatedMiB=[math]::Round($dedicated.Average,2)
            }
        }
    }
    $rows | Export-Csv -Path "$OutputDir/benchmarks.csv"
} finally {
    foreach ($key in $previous.Keys) {
        [Environment]::SetEnvironmentVariable("ROCKPORT_CAPTURE_$key", $previous[$key])
    }
}
