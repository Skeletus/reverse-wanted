param(
    [Parameter(Mandatory)][string]$Executable,
    [Parameter(Mandatory)][string]$OutputDirectory,
    [ValidateRange(1,2147483647)][int]$Frames = 1200,
    [ValidateSet('idle','stress','scripted')][string]$InputMode = 'idle',
    [string]$GameRoot = 'D:\NFS MW\Need for Speed Most Wanted 2005'
)
$ErrorActionPreference = 'Stop'
$output = (New-Item -ItemType Directory -Path $OutputDirectory).FullName
$settings = @{
    NFS_MW_PROFILE_FRAMES = "$Frames"
    NFS_MW_PROFILE_DIR = $output
    NFS_MW_PROFILE_INPUT = $InputMode
    NFS_MW_ROOT = $GameRoot
}
$previous = @{}
try {
    foreach ($key in $settings.Keys) {
        $previous[$key] = [Environment]::GetEnvironmentVariable($key)
        [Environment]::SetEnvironmentVariable($key, $settings[$key])
    }
    $game = Start-Process -FilePath (Resolve-Path $Executable).Path -ArgumentList '--rockport' -PassThru -WindowStyle Hidden -RedirectStandardOutput "$output/stdout.log" -RedirectStandardError "$output/stderr.log"
} finally {
    foreach ($key in $previous.Keys) {
        [Environment]::SetEnvironmentVariable($key, $previous[$key])
    }
}
$origin = [DateTimeOffset]::UtcNow.ToUnixTimeMilliseconds() / 1000.0
$watch = [Diagnostics.Stopwatch]::StartNew()
@{epoch_s=$origin; pid=$game.Id} | ConvertTo-Json | Set-Content "$output/start.json"
while (!$game.HasExited) {
    $game.Refresh()
    if ($game.HasExited) { break }
    $sample = [ordered]@{ elapsed_s=$watch.Elapsed.TotalSeconds; cpu_s=$game.TotalProcessorTime.TotalSeconds; rss=$game.WorkingSet64; peak_rss=$game.PeakWorkingSet64; private_bytes=$game.PrivateMemorySize64 }
    # Windows publishes the GPU engine instances only after device creation.
    $engines = @(Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUEngine | Where-Object Name -like "pid_$($game.Id)_*engtype_3D")
    if ($engines.Count) { $sample.gpu_3d_percent = ($engines | Measure-Object UtilizationPercentage -Maximum).Maximum }
    $sample | ConvertTo-Json -Compress | Add-Content "$output/samples.jsonl"
    Start-Sleep -Milliseconds 500
}
$game.WaitForExit()
if ($game.ExitCode -ne 0) { throw "Game exited with $($game.ExitCode). See $output/stderr.log." }
