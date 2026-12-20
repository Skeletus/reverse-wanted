param(
    [Parameter(Mandatory)][string]$OutputDir,
    [string]$Executable = 'target/debug/examples/graphics.exe'
)
$ErrorActionPreference = 'Stop'
$previous = $env:ROCKPORT_GRAPHICS_BENCH
try {
    $env:ROCKPORT_GRAPHICS_BENCH = '1'
    New-Item -ItemType Directory -Force -Path $OutputDir | Out-Null
    $gpu = Get-Command nvidia-smi -ErrorAction SilentlyContinue
    $samples = @()
    $proc = Start-Process -FilePath $Executable `
        -ArgumentList ('"' + $OutputDir + '"') -PassThru -WindowStyle Hidden `
        -RedirectStandardError "$OutputDir/log.txt"
    while (!$proc.HasExited) {
        if ($gpu -and (Test-Path "$OutputDir/measuring")) {
            $samples += & $gpu --query-gpu=utilization.gpu,memory.used --format=csv,noheader,nounits
        }
        Start-Sleep -Milliseconds 150
    }
    if ($samples.Count) {
        Set-Content -Path "$OutputDir/gpu.csv" -Value $samples -Encoding ascii
    }
    if ($proc.ExitCode -ne 0) { throw "Capture failed. See $OutputDir/log.txt" }
} finally {
    $env:ROCKPORT_GRAPHICS_BENCH = $previous
}
