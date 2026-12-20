param([Parameter(Mandatory)][string]$Player,[Parameter(Mandatory)][string]$Report)
$ErrorActionPreference='Stop'
$dir=(Resolve-Path $Player).Path
$out=(New-Item -Path $Report -ItemType Directory).FullName
$env:NFS_MW_ROOT=Join-Path $dir 'data'
$env:NFSMW_GAME_ROOT=$env:NFS_MW_ROOT
$env:ROCKPORT_PROFILE_DIR=Join-Path $out 'profiles'
$env:ROCKPORT_FFMPEG=Join-Path $dir 'bin\ffmpeg.exe'
$env:ROCKPORT_VGMSTREAM=Join-Path $dir 'bin\vgmstream-cli.exe'
$env:ROCKPORT_ENVIRONMENT='remastered'
$tests=@{}
foreach($line in Get-Content 'target/m13/test-build.log'){
    if($line -match 'Executable .+ \((.+\.exe)\)$'){
        $src=(Resolve-Path -LiteralPath $Matches[1]).Path
        $name=[IO.Path]::GetFileName($src).Split('-')[0]
        $tests[$name]=Join-Path $out "$name.exe"
        Copy-Item -LiteralPath $src -Destination $tests[$name]
    }
}
Copy-Item -LiteralPath 'target/release/examples/player_check.exe' -Destination $out
$expected=(Get-Content 'tools/player-inputs.json' -Raw | ConvertFrom-Json -AsHashtable).game['TRACKS/STREAML2RA.BUN']
Set-Location -LiteralPath $dir
$env:PATH="$env:SystemRoot\System32;$env:SystemRoot"
$failed=@()
& "$out/player_check.exe" $env:NFS_MW_ROOT *> "$out/world.log"
if($LASTEXITCODE -or (Get-Content "$out/world.log" -First 1) -ne "stream $expected"){$failed+='world'}
$filters=[ordered]@{
    rockport_game=@('--include-ignored')
    rockport_media=@('--include-ignored')
    rockport_assets=@('--include-ignored','installed_racer_catalog','installed_dealership_and_stages','installed_tuning_uses_valid_powertrain','installed_tandems','installed_semi','installed_pursuit_driving_tables')
    rockport_runtime=@('--include-ignored','installed_full_progression','installed_thresholds_and_shop','installed_multi_chase_settlement','installed_incidents_and_rewards','installed_speedtrap_finish_in_pursuit','installed_player_fleet','installed_pursuit_launches','installed_drive_intro','installed_tuning_adjusts','audio_weather::','audio_shift_assets::','audio_environment::spatial::','installed_bmw_audio_reference','installed_ramps_splice','installed_routes','installed_career_gates','installed_barriers')
    racing=@('--include-ignored')
    nfsmw_render=@('--test')
    rockport_world=@('--include-ignored','streaming::')
}
foreach ($name in $filters.Keys){
    $choices=$filters[$name]
    & $tests[$name] @choices --test-threads=1 --nocapture *> "$out/$name.log"
    if($LASTEXITCODE){$failed+=$name}
    Get-Content "$out/$name.log" -Tail 4
}
if($failed){throw "Failures in $failed"}
