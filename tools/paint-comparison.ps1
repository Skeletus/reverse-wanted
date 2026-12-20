# Run from the repository root with NFS_MW_ROOT set. Use separate output
# directories for the two builds and the same graphics example in each.
param(
    [Parameter(Mandatory)][string]$OutputDir,
    [string]$Executable = 'target/debug/examples/graphics.exe',
    [string]$Baseline
)
$ErrorActionPreference = 'Stop'
if (Test-Path -LiteralPath $OutputDir) { throw "Choose a new directory for captures" }
$settings = @('ROCKPORT_STATIC_ONLY','ROCKPORT_INSPECT_CAR','ROCKPORT_CAPTURE_QUALITY',
    'ROCKPORT_CAPTURE_SITE','ROCKPORT_CAPTURE_HOUR','ROCKPORT_HOOD_SEQUENCE','ROCKPORT_ASSEMBLY_ONLY')
$previous = @{}
foreach ($key in $settings) { $previous[$key] = [Environment]::GetEnvironmentVariable($key) }
try {
    $env:ROCKPORT_ASSEMBLY_ONLY = $null
    $env:ROCKPORT_STATIC_ONLY = '1'
    $env:ROCKPORT_INSPECT_CAR = '1'
    $env:ROCKPORT_CAPTURE_QUALITY = 'balanced'
    foreach ($case in 'day','highlands','night','sunset') {
        $env:ROCKPORT_CAPTURE_SITE = if ($case -eq 'highlands') { 'highlands' } else { 'street' }
        $env:ROCKPORT_CAPTURE_HOUR = switch ($case) {
            'sunset' { '17.6' }
            'night' { '23' }
            default { '15.5' }
        }
        $env:ROCKPORT_HOOD_SEQUENCE = if ($case -eq 'day') { '1' } else { $null }
        $out = Join-Path $OutputDir $case
        & "$PSScriptRoot/graphics-benchmark.ps1" $out $Executable
        if ($case -eq 'day') {
            $start = Get-FileHash "$out/street-hood.png"
            $end = Get-FileHash "$out/hood-check-12.png"
            if ($start.Hash -ne $end.Hash) { throw "Hood did not return to the initial frame" }
        }
        if ($Baseline) {
            $old = Join-Path $Baseline $case
            foreach ($view in 'street','street-front','street-rear','street-detail','street-hood','street-wheel') {
                foreach ($suffix in '.txt','-render.txt') {
                    $a = (Get-Content "$old/$view$suffix" -Raw).Split([string[]]@('Last render CPU'),[StringSplitOptions]::None)[0]
                    $b = (Get-Content "$out/$view$suffix" -Raw).Split([string[]]@('Last render CPU'),[StringSplitOptions]::None)[0]
                    if ($a -cne $b) { throw "Camera or draw counts changed in $case/$view" }
                }
            }
            $a = (Get-Content "$old/street-vehicle.txt" -Raw) -split ',resident='
            $b = (Get-Content "$out/street-vehicle.txt" -Raw) -split ',resident='
            if ($a[0] -cne $b[0]) { throw "Vehicle state changed in $case" }
        }
        Write-Output "$case  $(Get-Content "$out/street-gpu.txt")"
    }
} finally {
    foreach ($key in $settings) { [Environment]::SetEnvironmentVariable($key, $previous[$key]) }
}
