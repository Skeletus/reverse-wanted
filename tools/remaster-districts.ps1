# A/B comparison between two different builds, both running Remastered.
# Run from the workspace root in PowerShell 7. The previous executable must
# be archived before the new one is built. No benchmark or simulation changes.
param(
    [ValidateSet('previous','updated','baseline','gallery','both')][string]$Mode = 'updated',
    [string]$Previous = 'target/previous-pass/graphics.exe',
    [string]$Updated = 'target/release/examples/graphics.exe',
    [string]$RawDir = 'target/previous-pass/captures',
    [string[]]$Locations
)
$ErrorActionPreference = 'Stop'
$output = 'analysis/remaster/districts'
# Title, focus sector, spawn, inspection camera eye XYZ + target XYZ, hour.
$views = [ordered]@{
    shops = @('College storefronts',141,'street','323 173.7 -2555.1 339 174.2 -2556','15.5')
    house = @('Colonial house',144,'920.3 152.7 -2616.77 0.33','906 158.2 -2619 915.2 157.8 -2630.85','15.5')
    arches = @('East Park arches',256,'2303.459 104 20.137 1','2260 107 29.8 2270.65 107.5 46.72','15.5')
    warehouse = @('Industrial waterfront',1660,'3128.6667 21 -470.04166 -1.5','3109 22 -487 3140 31 -489','15.5')
    canopy = @('Autumn canopy',141,'street','340 172 -2506 327 174 -2501','15.5')
    garden = @('Roadside planting',849,'364.52 180 -2901.4 -0.1','358 185.6 -2907.3 361.5 183.6 -2912.8','15.5')
    woods = @('Mixed woodland',1657,'3376 87.8 -2002 -1.755','3420 98 -2052 3422 101 -2077','15.5')
    skyline = @('Asylum Road skyline',1657,'3376 87.8 -2002 -1.755','3408 96 -2018 3446 98 -2041','15.5')
}
foreach ($name in $Locations) {
    if (!$views.Contains($name)) { throw "Unknown location $name" }
}
if (!$env:NFS_MW_ROOT -and $Mode -notin @('baseline','gallery')) { throw 'Set NFS_MW_ROOT to the local game installation.' }
if ($env:NFS_MW_ROOT) {
    $root = (Resolve-Path -LiteralPath $env:NFS_MW_ROOT).Path.TrimEnd('\','/') + [IO.Path]::DirectorySeparatorChar
    foreach ($path in $RawDir, $output) {
        $full = [IO.Path]::GetFullPath($path, $PWD.Path).TrimEnd('\','/') + [IO.Path]::DirectorySeparatorChar
        if ($full.StartsWith($root, [StringComparison]::OrdinalIgnoreCase)) { throw "Invalid output path $path" }
    }
}
$builds = [ordered]@{ previous = $Previous; updated = $Updated }
$keys = @('ENVIRONMENT','ENVIRONMENT_SIZE','CAPTURE_SITE','CAPTURE_VIEW','CAPTURE_HOUR','CAPTURE_WETNESS',
    'CAPTURE_RESOLUTION','CAPTURE_QUALITY','DRIVE_FRAMES','GRAPHICS_BENCH','INSPECT_CAR',
    'INSPECT_ENVIRONMENT','COVER_DRIVE','START_KMH','ASSEMBLY_ONLY','INSPECT_GROUND')
$old = @{}
try {
    foreach ($key in $keys) {
        $old[$key] = [Environment]::GetEnvironmentVariable("ROCKPORT_$key")
        Remove-Item -LiteralPath "Env:ROCKPORT_$key" -ErrorAction SilentlyContinue
    }
    $env:ROCKPORT_CAPTURE_RESOLUTION = '1920x1080'
    $env:ROCKPORT_CAPTURE_QUALITY = 'balanced'
    $env:ROCKPORT_CAPTURE_WETNESS = '0'
    foreach ($side in $builds.Keys) {
        if ($Mode -notin @('both', $side)) { continue }
        $exe = $builds[$side]
        $binary = (Get-FileHash -LiteralPath $exe).Hash
        foreach ($name in $views.Keys) {
            if ($Locations -and $name -notin $Locations) { continue }
            $title, $sector, $site, $camera, $hour = $views[$name]
            $env:ROCKPORT_CAPTURE_SITE = $site
            $env:ROCKPORT_CAPTURE_VIEW = $camera
            $env:ROCKPORT_CAPTURE_HOUR = $hour
            $dir = Join-Path $RawDir "$side/$name"
            New-Item -ItemType Directory -Force -Path $dir | Out-Null
            Write-Host "Capturing $title ($side)"
            & $exe $dir --environment remastered 2> "$dir/log.txt"
            if ($LASTEXITCODE -ne 0) {
                Get-Content "$dir/log.txt" -Tail 4 | Write-Warning
                throw "Capture failed for $name. See $dir/log.txt"
            }
            [ordered]@{ executable = $binary; sector = $sector; spawn = $site; camera = $camera; hour = $hour } |
                ConvertTo-Json | Set-Content "$dir/pose.json" -Encoding utf8
        }
    }
} finally {
    foreach ($key in $old.Keys) {
        if ($null -eq $old[$key]) { Remove-Item -LiteralPath "Env:ROCKPORT_$key" -ErrorAction SilentlyContinue }
        else { [Environment]::SetEnvironmentVariable("ROCKPORT_$key", $old[$key]) }
    }
}
if ($Locations -and $Mode -notin @('baseline','gallery')) {
    Write-Host "Recorded selected views in $RawDir. Use -Mode baseline or -Mode gallery to publish the full set."
    return
}

function Read-Field([string]$Text, [string]$Pattern) {
    if ($Text -match $Pattern) { return $Matches[1] }
    throw "Could not find $Pattern in capture $dir"
}

function Read-District([string]$Side, [string]$Key) {
    $title, $sector, $site, $camera, $hour = $views[$Key]
    $dir = Join-Path $RawDir "$Side/$Key"
    $config = Get-Content "$dir/environment.json" -Raw | ConvertFrom-Json
    $pose = Get-Content "$dir/pose.json" -Raw | ConvertFrom-Json
    if ($config.active -ne 'remastered' -or $config.quality -ne 'balanced' -or
        $config.width -ne 1920 -or $config.height -ne 1080 -or $config.wetness -ne 0 -or
        $config.hour -ne $hour -or $pose.hour -ne $hour -or $pose.sector -ne $sector -or
        $pose.camera -cne $camera -or $pose.spawn -cne $site) { throw "Capture settings differ for $dir" }
    $png = [IO.File]::ReadAllBytes((Resolve-Path "$dir/street.png").Path)
    $w = [Net.IPAddress]::NetworkToHostOrder([BitConverter]::ToInt32($png,16))
    $h = [Net.IPAddress]::NetworkToHostOrder([BitConverter]::ToInt32($png,20))
    if ($w -ne 1920 -or $h -ne 1080) { throw "Wrong image size in $dir" }
    $stream = Get-Content "$dir/street-streaming.txt" -Raw
    $sectors = Read-Field $stream 'Sector IDs: (\[[^\r\n]+\])' | ConvertFrom-Json
    if ($sector -notin $sectors -or $stream -notmatch 'Pending upload sectors: 0\b' -or
        (Select-String -Quiet -Path "$dir/driving-streaming-telemetry.log" -Pattern 'asset error')) {
        throw "Target sector missing or unsettled in $dir"
    }
    $view = Get-Content "$dir/street.txt" -Raw
    $stats = Get-Content "$dir/street-render.txt" -Raw
    $minutes = [timespan]::FromHours([double]$hour)
    [pscustomobject]@{
        name = $Key; title = $title; sector = $sector; time = $minutes.ToString('hh\:mm')
        settings = $config; spawn = $site; camera = $camera
        adapter = Read-Field $view 'GPU: AdapterInfo \{ name: "([^"]+)"'
        projection = Read-Field $view 'View-projection \(column-major\): (\[[^\r\n]+\])'
        car = Read-Field (Get-Content "$dir/street-vehicle.txt" -Raw) '(position=.+?,yaw=.+?),'
        sectors = $sectors
        library = Read-Field (Get-Content "$dir/log.txt" -Raw) '(Rockport environment: \d+ surfaces[^\r\n]+)'
        executableSHA256 = $pose.executable
        pngSHA256 = (Get-FileHash "$dir/street.png").Hash
        visibleTriangles = [int](Read-Field $stats 'Visible triangles: (\d+)')
        visibleMeshes = [int](Read-Field $stats 'Visible meshes: (\d+)')
        streamedBytes = [long](Read-Field $stream 'overhead\): (\d+)')
    }
}

function Publish-DistrictImages([string]$Side) {
    New-Item -ItemType Directory -Force -Path "$output/$Side" | Out-Null
    foreach ($key in $views.Keys) {
        Copy-Item -LiteralPath "$RawDir/$Side/$key/street.png" -Destination "$output/$Side/$key.png"
    }
}

if ($Mode -in @('previous','baseline','both')) {
    $before = @(foreach ($key in $views.Keys) { Read-District previous $key })
    if (($before.executableSHA256 | Sort-Object -Unique).Count -ne 1) { throw 'Mixed previous builds' }
    Publish-DistrictImages previous
    $before | ConvertTo-Json -Depth 5 | Set-Content "$output/previous.json" -Encoding utf8
    Write-Host "Published $($before.Count) previous-build frames in $output/previous."
    if ($Mode -ne 'both') { return }
}

$before = Get-Content "$output/previous.json" -Raw | ConvertFrom-Json
$after = @(foreach ($key in $views.Keys) { Read-District updated $key })
if (($after.executableSHA256 | Sort-Object -Unique).Count -ne 1) { throw 'Mixed updated builds' }
if ($before.Count -ne $after.Count) { throw 'The previous and updated sets have different lengths.' }
for ($i=0; $i -lt $after.Count; $i++) {
    $a = $before[$i]
    $b = $after[$i]
    if ($a.pngSHA256 -ne (Get-FileHash "$output/previous/$($a.name).png").Hash) {
        throw "Previous image changed for $($a.name)"
    }
    foreach ($field in 'name','sector','time','spawn','camera','adapter','projection','car','sectors') {
        if (($a.$field -join ',') -cne ($b.$field -join ',')) { throw "$field mismatch at $($a.name)" }
    }
}
Publish-DistrictImages updated
$after | ConvertTo-Json -Depth 5 | Set-Content "$output/updated.json" -Encoding utf8

# Use the shared divider, thumbnail strip and keyboard controls without the
# original gallery's benchmark section. Both sides use the remastered mode.
$html = Get-Content "$PSScriptRoot/remaster-gallery.html" -Raw
$note = @'
    <p>Both images use the remastered environment on the same dry afternoon. Each pair matches the vehicle pose, camera projection and loaded sectors. Wind can move the foliage between captures.</p>
    <footer><span>Direct engine captures</span><div><a href="previous.json">Previous capture data</a><a href="updated.json">Updated capture data</a></div></footer>
'@
$html = $html -replace '(?s)<details open>.*?</footer>', $note
$html = $html -replace '(?s)\$\(''benchText''\)\.textContent.*?</script>', '</script>'
$html = $html.Replace('Environment comparison','Buildings and vegetation').Replace('repeat(9,',"repeat($($after.Count),")
$html = $html.Replace('Current','Previous').Replace('Remastered','Updated')
$html = $html.Replace("'current/'","'previous/'").Replace("'remastered/'","'updated/'")
$html = $html.Replace('% current, ','% previous, ').Replace('% remastered','% updated')
$html = $html.Replace("+(v.wet ? Math.round(v.wet*100)+'% wet' : 'dry')","+'Sector '+v.sector")
if ($html -match 'benchText|benchmarks\.csv|driving\.csv') { throw 'Unexpected gallery template format' }
$data = @{ views = @($after | Select-Object name,title,time,sector) }
$html.Replace('/*CAPTURE_DATA*/',($data | ConvertTo-Json -Depth 3 -Compress)) |
    Set-Content "$output/index.html" -Encoding utf8
Write-Host "Published $($after.Count) matched comparisons in $output/index.html."
