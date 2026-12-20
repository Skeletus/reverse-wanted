param([string]$Player, [ValidatePattern('^\d+\.\d+\.\d+$')][string]$Version='0.1.0')
$ErrorActionPreference='Stop'
Push-Location "$PSScriptRoot/.."
try {
    if (!$Player) {
        $name='setup-'+(Get-Date -Format yyyyMMddHHmmss)
        ./tools/build-player.ps1 -Name $name
        $Player="target/m13/$name/Rockport"
    }
    $Player=(Resolve-Path $Player).Path
    $out=(New-Item -Force -ItemType Directory "target/private-$Version").FullName
    $compiler="$env:USERPROFILE\AppData\Local\Programs\Inno Setup 6\ISCC.exe"
    if (!(Test-Path $compiler)) { $compiler=(Get-Command ISCC.exe).Source }
    $crt=Get-ChildItem 'C:\Program Files*\Microsoft Visual Studio\*\*\VC\Redist\MSVC\*\x64\*CRT\vcruntime140.dll' | Select-Object -Last 1
    if (!$crt) {throw 'Missing Visual Studio x64 VC redist'}
    $manifest="$Player/manifest.json"
    if ((Get-FileHash $manifest).Hash -eq "95B344A26CD58364EA15EDA58ECF0D1C7BBA5E33FB3FABE07C22ED6A1DD398A9") {
        $expected=(Get-Content $manifest -Raw | ConvertFrom-Json -AsHashtable).files.Keys
        $actual=Get-ChildItem $Player -Recurse -Force -File | ForEach-Object { [IO.Path]::GetRelativePath($Player,$_.FullName).Replace("\","/") }
        if (Compare-Object (@($expected)+"manifest.json") $actual) {throw "Unexpected private payload"}
    } else {
        node tools/verify-player.mjs $Player
        if ($LASTEXITCODE) {throw "Player audit failed"}
    }
    $check=Start-Process "$Player/rockport-game.exe" -ArgumentList '--verify-install' -WindowStyle Hidden -Wait -PassThru
    if ($check.ExitCode) {throw 'Manifest mismatch'}
    & "$PSScriptRoot/art.ps1" $out
    & $compiler /Qp "/DGameVersion=$Version" "/DPlayer=$Player" "/DCRT=$($crt.FullName)" "/DOut=$out" installer/player.iss
    if ($LASTEXITCODE) {throw 'Compiler failed'}
    $files=Get-ChildItem $Player -Recurse -File -Force
    [ordered]@{
        version=$Version
        privateTestOnly=$true
        playerFiles=$files.Count
        playerBytes=($files | Measure-Object Length -Sum).Sum
        runtimeBytes=$crt.Length
        installedBytesBeforeUninstaller=($files | Measure-Object Length -Sum).Sum+$crt.Length
        setupBytes=(Get-Item "$out/Setup.exe").Length
        sha256=(Get-FileHash "$out/Setup.exe").Hash
    } | ConvertTo-Json | Set-Content "$out/size.json"
} finally { Pop-Location }

