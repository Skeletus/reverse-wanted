param([string]$Label='manual-replay',[ValidateSet('idle','scripted')][string]$InputMode='idle',[int]$Frames=1800,[int]$SampleSeconds=90)
$ErrorActionPreference='Stop'
$workspace=Split-Path -Parent $PSScriptRoot
Push-Location -LiteralPath $workspace
try {
    if (-not $env:NFS_MW_ROOT) {throw 'Set NFS_MW_ROOT to the original game directory'}
    cargo build -p nfsmw-drive --offline
    if ($LASTEXITCODE -ne 0) {throw 'Build failed'}
    if ($Label -notmatch '^[a-zA-Z0-9_-]+$') {throw 'Label must be a simple directory name'}
    $destination=Join-Path $workspace "analysis/m5/performance-$Label"
    New-Item -ItemType Directory -Force -Path $destination | Out-Null
    $env:NFS_MW_PROFILE_DIR=$destination
    $env:NFS_MW_PROFILE_FRAMES="$Frames"
    $env:NFS_MW_PROFILE_INPUT=$InputMode
    $profileRun=Start-Process -FilePath (Join-Path $workspace 'target/debug/nfsmw-drive.exe') -ArgumentList @('--rosewood','--game-root',('"'+$env:NFS_MW_ROOT+'"')) -WindowStyle Hidden -PassThru -RedirectStandardOutput "$destination/application.log" -RedirectStandardError "$destination/application-errors.log"
    python tools/profile_process.py $profileRun.Id --duration $SampleSeconds --output "$destination/process.csv"
    $profileRun.WaitForExit()
    python tools/summarize_m5_profile.py $destination --out "$destination/summary.json"
    if ($profileRun.ExitCode -ne 0) {throw "Application failed: $($profileRun.ExitCode); see profile logs"}
} finally {
    Remove-Item Env:NFS_MW_PROFILE_DIR,Env:NFS_MW_PROFILE_FRAMES,Env:NFS_MW_PROFILE_INPUT -ErrorAction SilentlyContinue
    Pop-Location
}
