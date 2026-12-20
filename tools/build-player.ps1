param([ValidatePattern('^[a-zA-Z0-9_-]+$')][string]$Name = ('release-' + (Get-Date -Format yyyyMMdd-HHmmss)))
$ErrorActionPreference='Stop'
Push-Location (Split-Path -Parent $PSScriptRoot)
try {
    if(!$env:NFS_MW_ROOT){$env:NFS_MW_ROOT='C:\NFS MW 2005'}
    if(!$env:ROCKPORT_FFMPEG){
        $env:ROCKPORT_FFMPEG=(Get-ChildItem "$env:ProgramFiles\Lenovo\LegionSpace\*\gamingai\services\editor\ffmpeg.exe" -ErrorAction SilentlyContinue | Select-Object -Last 1).FullName
    }
    if(!$env:ROCKPORT_FFMPEG){throw 'Set ROCKPORT_FFMPEG to the supported FFmpeg executable.'}
    if(!$env:ROCKPORT_VGMSTREAM){
        $archive='target/m13/vgmstream-win64.zip'
        $decoder='target/m13/vgm/vgmstream-cli.exe'
        if(!(Test-Path -LiteralPath $decoder)){
            New-Item -ItemType Directory -Path target/m13 -Force | Out-Null
            if(!(Test-Path -LiteralPath $archive)){
                Invoke-WebRequest -Uri 'https://github.com/vgmstream/vgmstream/releases/download/r2168/vgmstream-win64.zip' -OutFile $archive
            }
            if((Get-FileHash $archive).Hash -ne '692d45070852a35c1fa42726aa3c9de528e44eec925d37d99b1074256b99a229'){throw 'Decoder checksum mismatch'}
            Expand-Archive -LiteralPath $archive -DestinationPath target/m13/vgm
        }
        $env:ROCKPORT_VGMSTREAM=(Resolve-Path -LiteralPath $decoder).Path
    }
    node tools/build-player.mjs $Name
    if($LASTEXITCODE){throw "Packaging failed for $Name"}
} finally {Pop-Location}
