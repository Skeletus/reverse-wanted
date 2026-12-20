# Windows GPU Process Memory reports bytes per adapter. Sample the renderer PID
# only while its offscreen benchmark is timing frames, excluding asset upload.
param(
    [Parameter(Mandatory)][string]$OutputDir,
    [string]$Executable = 'target/debug/examples/graphics.exe'
)
$ErrorActionPreference = 'Stop'
$previous = $env:ROCKPORT_GRAPHICS_BENCH
$class = 'Win32_PerfRawData_GPUPerformanceCounters_GPUProcessMemory'
try {
    Get-CimInstance -ClassName $class | Out-Null
    $env:ROCKPORT_GRAPHICS_BENCH = '1'
    $directory = (New-Item -ItemType Directory -Force -Path $OutputDir).FullName
    $marker = Join-Path $directory 'measuring'
    if (Test-Path -LiteralPath $marker) { throw "Benchmark marker exists in $directory. Use a fresh directory." }
    $proc = Start-Process -FilePath $Executable -WindowStyle Hidden -PassThru `
        -ArgumentList ('"' + $directory + '"') -RedirectStandardError "$directory/log.txt"
    $samples = while (!$proc.HasExited) {
        if (Test-Path -LiteralPath $marker) {
            $rows = Get-CimInstance -ClassName $class -Filter "Name LIKE 'pid_$($proc.Id)_%'" |
                Where-Object { $_.Name.StartsWith("pid_$($proc.Id)_") }
            if ($rows -and (Test-Path -LiteralPath $marker)) {
                [pscustomobject]@{
                    TimestampUtc = [datetime]::UtcNow.ToString('o')
                    ProcessId = $proc.Id
                    DedicatedMiB = ($rows | Measure-Object DedicatedUsage -Sum).Sum / 1MB
                    SharedMiB = ($rows | Measure-Object SharedUsage -Sum).Sum / 1MB
                }
            }
        }
        Start-Sleep -Milliseconds 250
    }
    $proc.WaitForExit()
    if ($proc.ExitCode -ne 0) { throw "Capture failed. See $directory/log.txt" }
    if (!$samples) { throw 'No GPU process memory samples during the measured interval.' }
    $samples | Export-Csv -Path "$directory/gpu-memory.csv"
    $samples | Measure-Object DedicatedMiB, SharedMiB -Average -Maximum |
        Select-Object Property, Count, Average, Maximum
} finally {
    $env:ROCKPORT_GRAPHICS_BENCH = $previous
}
