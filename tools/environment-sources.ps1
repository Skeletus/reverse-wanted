# Acquire the CC0 source maps for the local material pack. Never touches the game installation.
param([ValidateSet(1,2,4)][int]$Size = 2)
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot
$cache = Join-Path $root "target/environment-sources"
$pinned = Get-Content -Raw (Join-Path $PSScriptRoot "environment-2k.sha256.json") | ConvertFrom-Json
New-Item -ItemType Directory -Force -Path $cache | Out-Null
foreach ($material in (Get-Content -Raw (Join-Path $PSScriptRoot "environment-library.json") | ConvertFrom-Json)) {
    if ($material.id -cnotmatch '^[A-Za-z0-9]+$') {throw "Invalid material id"}
    $name = "$($material.id)_${Size}K-JPG"
    $archive = Join-Path $cache "$name.zip"
    if (!(Test-Path -LiteralPath $archive)) {
        Write-Output "Downloading $name from ambientCG"
        curl.exe --proto "=https" --proto-redir "=https" --fail --silent --show-error --location --retry 3 --max-time 180 "https://ambientcg.com/get?file=$name.zip" -o "$archive.part"
        if ($LASTEXITCODE -ne 0) {throw "Cannot download $name"}
        if ($Size -eq 2 -and (Get-FileHash -Algorithm SHA256 -LiteralPath "$archive.part").Hash -ne $pinned.($material.id)) {
            throw "Downloaded $name differs from the reviewed ambientCG source."
        }
        Move-Item -LiteralPath "$archive.part" -Destination $archive
    } elseif ($Size -eq 2 -and (Get-FileHash -Algorithm SHA256 -LiteralPath $archive).Hash -ne $pinned.($material.id)) {
        throw "Cached $name differs from the reviewed ambientCG source."
    }
    $zip = [IO.Compression.ZipFile]::OpenRead($archive)
    try {
        foreach ($entry in $zip.Entries) {
            if ($entry.Name -match '_(Color|NormalGL|AmbientOcclusion|Roughness|Metalness)\.jpg$') {
                $dest = Join-Path $cache "${name}_$($Matches[1]).jpg"
                [IO.Compression.ZipFileExtensions]::ExtractToFile($entry,$dest,$true)
            }
        }
    } finally { $zip.Dispose() }
}
