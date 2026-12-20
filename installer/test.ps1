param([Parameter(Mandatory)][string]$Setup,[string]$NavigationTest)
$ErrorActionPreference='Stop'
$Setup=(Resolve-Path $Setup).Path
if (Test-Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Rockport.Private.Player_is1') {throw 'Use a clean account'}
$root=Join-Path $env:TEMP ("Rockport QA "+[guid]::NewGuid())
New-Item -ItemType Directory $root
$dir="$root/Player"
if ($NavigationTest) {Copy-Item $NavigationTest "$root/navigation.exe"}
function Invoke-CheckedProcess($file,$options) {
    $p=Start-Process $file -ArgumentList $options -WindowStyle Hidden -PassThru -Wait
    if ($p.ExitCode) {throw "$file exited $($p.ExitCode)"}
}
Push-Location $root
try {
    $env:PATH="$env:SystemRoot\System32;$env:SystemRoot"
    $env:NFS_MW_ROOT=$env:NFSMW_GAME_ROOT=$null
    $env:ROCKPORT_PROFILE_DIR="$root/profiles"
    Invoke-CheckedProcess $Setup ('/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /NOICONS /TASKS="" /DIR="'+$dir+'" /LOG="'+$root+'/install.log"')
    Invoke-CheckedProcess "$dir/rockport-game.exe" '--verify-install'
    if ($NavigationTest) {
        $env:NFS_MW_ROOT="$dir/data"
        $env:ROCKPORT_FFMPEG="$dir/bin/ffmpeg.exe"
        $env:ROCKPORT_VGMSTREAM="$dir/bin/vgmstream-cli.exe"
        $test=Start-Process "$root/navigation.exe" -ArgumentList "installed_standalone_navigation --ignored --test-threads=1" -WindowStyle Hidden -Wait -PassThru -RedirectStandardOutput "$root/navigation.log" -RedirectStandardError "$root/errors.log"
        Get-Content navigation.log -Tail 8
        if ($test.ExitCode -or !(Select-String -Path navigation.log -Pattern '1 passed')) {throw 'Navigation test failed'}
    }
} finally {
    Pop-Location
    if (Test-Path "$dir/unins000.exe") {
        Invoke-CheckedProcess "$dir/unins000.exe" '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART'
        if (Test-Path "$dir/rockport-game.exe") {throw 'Uninstall failed'}
    }
}
