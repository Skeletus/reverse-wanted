param([Parameter(Mandatory)][string]$Name,[string]$Player,[switch]$Camera,[switch]$Present)
$ErrorActionPreference='Stop'
$repo=Split-Path -Parent $PSScriptRoot
$out=Join-Path $repo "target\m13\$Name"
if(Test-Path -LiteralPath $out){throw "Choose a fresh run name"}
$exe=Join-Path $repo 'target\release\rockport-game.exe'
$cwd=$repo
if($Player){
    $cwd=(Resolve-Path -LiteralPath $Player).Path
    $env:NFS_MW_ROOT=Join-Path $cwd 'data'
    $env:ROCKPORT_FFMPEG=Join-Path $cwd 'bin\ffmpeg.exe'
    $env:ROCKPORT_VGMSTREAM=Join-Path $cwd 'bin\vgmstream-cli.exe'
    $exe=Join-Path (Split-Path -Parent $cwd) 'qa-player.exe'
    if(!(Test-Path -LiteralPath $exe)){Copy-Item -LiteralPath (Join-Path $repo 'target\release\rockport-game.exe') -Destination $exe}
}
$env:NFSMW_GAME_ROOT=$env:NFS_MW_ROOT
$env:ROCKPORT_QA_TOUR=$out
$env:NFS_MW_PROFILE_DIR="$out-trace"
$env:ROCKPORT_QA_CAMERA=if($Camera){'1'}else{$null}
$env:ROCKPORT_QA_PRESENT=if($Present){'1'}else{$null}
$env:ROCKPORT_ENVIRONMENT='remastered'
$clock=[Diagnostics.Stopwatch]::StartNew()
$app=Start-Process -FilePath $exe -WindowStyle Hidden -WorkingDirectory $cwd -PassThru -RedirectStandardError "$out.log"
$samples=while(!$app.WaitForExit(1000)){
    $app.Refresh()
    if($app.HasExited){break}
    $gpu=& nvidia-smi.exe --query-gpu=utilization.gpu,memory.used --format=csv,noheader,nounits | Select-Object -First 1
    [pscustomobject]@{
        wall=$clock.Elapsed.TotalSeconds
        cpu=$app.TotalProcessorTime.TotalSeconds
        ram=$app.WorkingSet64
        private=$app.PrivateMemorySize64
        gpu=($gpu -split ', ')[0]
        vram=($gpu -split ', ')[1]
    }
}
if($samples){$samples | Export-Csv -LiteralPath "$out-samples.csv"}
if($app.ExitCode -ne 0){
    Get-Content (Join-Path $cwd 'rockport-game.log') -Tail 5 -ErrorAction SilentlyContinue
    throw "Player exited with $($app.ExitCode)"
}
Get-Content "$out\tour.log"
