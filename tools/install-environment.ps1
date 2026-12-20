#requires -Version 7.0
# Build an environment pack outside the game installation, verify it, then enable Auto.
[CmdletBinding()]
param(
    [ValidateSet(1,2,4)][int]$Size = 2,
    [switch]$VerifyOnly,
    [switch]$FacadesOnly,
    [switch]$SurfacesOnly
)
$ErrorActionPreference = 'Stop'
Push-Location (Split-Path $PSScriptRoot)
try {
    $dir = Join-Path $PWD '.rockport/environment'
    $manifest = Join-Path $dir 'manifest.json'
    if (!$VerifyOnly -and !$FacadesOnly -and !$SurfacesOnly) {
        if (!$env:NFS_MW_ROOT -or !(Test-Path -LiteralPath $env:NFS_MW_ROOT -PathType Container)) {
            throw 'Set NFS_MW_ROOT to the local Most Wanted 2005 installation.'
        }
        & "$PSScriptRoot/environment-sources.ps1" -Size $Size
        cargo run --locked --release --manifest-path tools/environment-cook/Cargo.toml -- $Size
        if ($LASTEXITCODE) { throw 'Could not build surface maps.' }
        cargo run --locked -p rockport-assets --example environment_models
        if ($LASTEXITCODE) { throw 'Could not build street models.' }
    }

    $library = Get-Content -Raw "$PSScriptRoot/environment-library.json" | ConvertFrom-Json
    $pins = Get-Content -Raw "$PSScriptRoot/environment-2k.sha256.json" | ConvertFrom-Json
    $pack = Get-Content -Raw -LiteralPath $manifest | ConvertFrom-Json
    if ($pack.version -ne 1 -or $pack.size -notin @(1024,2048,4096) -or $pack.layers.Count -ne $library.Count) {
        throw 'Incompatible environment manifest.'
    }
    for ($i = 0; $i -lt $library.Count; $i++) {
        $layer = $pack.layers[$i]
        $source = $library[$i]
        if ($layer.id -cne $source.id -or $layer.kind -cne $source.kind -or
            ($layer.metres -join ',') -cne ($source.metres -join ',') -or
            $layer.license -cne 'CC0-1.0' -or $layer.url -cne "https://ambientcg.com/a/$($source.id)" -or
            $layer.archive_sha256 -cnotmatch '^[0-9a-f]{64}$' -or
            ($pack.size -eq 2048 -and $layer.archive_sha256 -ne $pins.($source.id))) {
            throw "Incorrect source or scale for $($source.id)."
        }
    }
    if (!$VerifyOnly -and !$SurfacesOnly) {
        $k = [int]($pack.size / 1024)
        cargo run --locked --release --manifest-path tools/environment-cook/Cargo.toml -- $k --facades
        if ($LASTEXITCODE) { throw 'Could not build local facade and bark textures.' }
    }
    $extra = Get-Content -Raw -LiteralPath "$dir/facades/manifest.json" | ConvertFrom-Json
    $spec = Get-Content -Raw "$PSScriptRoot/environment-facades.json" | ConvertFrom-Json
    if ($extra.version -ne 1 -or $extra.size -ne $pack.size -or $extra.layers.Count -ne $spec.Count) {
        throw 'Incompatible facade manifest.'
    }
    for ($i=0; $i -lt $spec.Count; $i++) {
        $layer = $extra.layers[$i]
        if ($layer.id -cne $spec[$i].id -or $layer.kind -cne $spec[$i].kind -or
            ($layer.metres -join ',') -cne ($spec[$i].metres -join ',')) { throw 'Facade layer order or scale changed.' }
    }
    function Test-EnvironmentChannels($info, $folder) {
      foreach ($encoding in 'bc','rgba') {
        $side = if ($encoding -eq 'bc') { $info.size } else { 512 }
        $stride = if ($encoding -eq 'bc') { 1 } else { 4 }
        $bytes = 0
        for (; $side -ge 4; $side /= 2) { $bytes += $side * $side * $stride * $info.layers.Count }
        foreach ($channel in 'base','normal','orm') {
            $name = "$channel.$encoding"
            $path = Join-Path $folder $name
            if ((Get-Item -LiteralPath $path).Length -ne $bytes -or
                (Get-FileHash -Algorithm SHA256 -LiteralPath $path).Hash -ne $info.files.$name) {
                throw "Invalid length or checksum for $name."
            }
        }
      }
    }
    Test-EnvironmentChannels $pack $dir
    Test-EnvironmentChannels $extra "$dir/facades"

    if (!$VerifyOnly) {
        $k = [int]($pack.size / 1024)
        cargo run --locked --release --manifest-path tools/environment-cook/Cargo.toml -- $k --surfaces
        if ($LASTEXITCODE) { throw 'Could not build detailed trunk and wall textures.' }
    }
    $detail = Get-Content -Raw -LiteralPath "$dir/surfaces/manifest.json" | ConvertFrom-Json
    $detailSpec = Get-Content -Raw "$PSScriptRoot/environment-surfaces.json" | ConvertFrom-Json
    if ($detail.version -ne 1 -or $detail.size -ne $pack.size -or $detail.layers.Count -ne $detailSpec.Count) {
        throw 'Incompatible detailed surface manifest.'
    }
    for ($i=0; $i -lt $detailSpec.Count; $i++) {
        $layer = $detail.layers[$i]
        if ($layer.id -cne $detailSpec[$i].id -or $layer.kind -cne $detailSpec[$i].kind -or
            ($layer.metres -join ',') -cne ($detailSpec[$i].metres -join ',')) { throw 'Surface layer order or scale changed.' }
    }
    Test-EnvironmentChannels $detail "$dir/surfaces"

    $models = Get-Content -Raw -LiteralPath "$dir/models.json" | ConvertFrom-Json -AsHashtable
    if ($models.version -ne 1 -or $models.models.Count -lt 9) { throw 'Incomplete model index.' }
    $checked = @{}
    foreach ($binding in $models.models.Values) {
        foreach ($relative in $binding.Values) {
            if ($relative -cnotmatch '^[A-Za-z0-9_/-][A-Za-z0-9_./-]*\.glb$' -or
                $relative.StartsWith('/') -or $relative.Contains('..')) { throw "Invalid model path $relative." }
            if ($checked.ContainsKey($relative)) { continue }
            $file = [IO.BinaryReader]::new([IO.File]::OpenRead((Join-Path $dir $relative)))
            try {
                if ($file.BaseStream.Length -gt 8MB -or $file.ReadUInt32() -ne 0x46546c67 -or
                    $file.ReadUInt32() -ne 2 -or $file.ReadUInt32() -ne $file.BaseStream.Length) {
                    throw "Invalid GLB header for $relative."
                }
            } finally { $file.Dispose() }
            $checked[$relative] = $true
        }
    }

    if (!$VerifyOnly -and !$detail.validated) {
        $detail.validated = $true
        [IO.File]::WriteAllText("$dir/surfaces/manifest.json.tmp", ($detail | ConvertTo-Json -Depth 12))
        [IO.File]::Move("$dir/surfaces/manifest.json.tmp", "$dir/surfaces/manifest.json", $true)
    }
    if (!$VerifyOnly -and !$extra.validated) {
        $extra.validated = $true
        [IO.File]::WriteAllText("$dir/facades/manifest.json.tmp", ($extra | ConvertTo-Json -Depth 12))
        [IO.File]::Move("$dir/facades/manifest.json.tmp", "$dir/facades/manifest.json", $true)
    }
    if (!$VerifyOnly -and !$pack.validated) {
        $pack.validated = $true
        [IO.File]::WriteAllText("$manifest.tmp", ($pack | ConvertTo-Json -Depth 12))
        [IO.File]::Move("$manifest.tmp", $manifest, $true)
    }
    Write-Host "Verified $($library.Count + $spec.Count + $detailSpec.Count) layers at $($pack.size)px, eighteen texture files and $($checked.Count) models. Auto enabled = $($pack.validated). Facades enabled = $($extra.validated). Surfaces enabled = $($detail.validated)"
} finally {
    Pop-Location
}
