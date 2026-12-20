# Compare two Remastered builds at identical camera poses. Run in PowerShell 7
# from the workspace root. Reuse pass 2 images at unchanged cameras.
param(
    [ValidateSet('previous','updated','baseline','gallery')][string]$Mode = 'updated',
    [string]$Previous = 'target/shell-baseline/graphics.exe',
    [string]$Updated = 'target/release/examples/graphics.exe',
    [string]$RawDir = 'target/shell-baseline/captures',
    [string[]]$Locations
)
$ErrorActionPreference = 'Stop'
$output = 'analysis/remaster/shells'
$districts = 'analysis/remaster/districts'
$saved = @{}
foreach ($entry in Get-Content "$districts/updated.json" -Raw | ConvertFrom-Json) {
    $saved[$entry.name] = $entry
}
function New-View($Name,$Title,$From,$Camera) {
    $source = $saved[$From]
    if (!$source) { throw "Missing district $From" }
    if (!$Camera) { $Camera = $source.camera }
    [pscustomobject]@{
        name=$Name; title=$Title; sector=$source.sector; spawn=$source.spawn
        camera=$Camera; hour=$source.settings.hour
    }
}
$views = @(
    New-View roofs 'College rooftops' shops '369 195 -2508 326 184 -2555'
    New-View street 'College intersection' shops '377 168.8 -2458 355 171.5 -2502'
    New-View shops 'College storefronts' shops
    New-View sashes 'Upper windows' shops '331.2 177.9 -2547.1 334.4 177.8 -2553.4'
    New-View dormers 'Dormers and eaves' house '915 166.5 -2619 915.2 162 -2630.85'
    New-View mill 'East Park mill' arches '2246 123 -7 2274 112 44'
    New-View dock 'Dockside roofs' warehouse '3080 51 -455 3140 34 -489'
    New-View warehouse 'Industrial waterfront' warehouse
    New-View woods 'Mixed woodland' woods
    New-View skyline 'Asylum Road skyline' skyline
)
foreach ($name in $Locations) {
    if ($name -notin $views.name) { throw "Unknown location $name. Choose from $($views.name -join ', ')." }
}
if ($env:NFS_MW_ROOT) {
    $root = (Resolve-Path -LiteralPath $env:NFS_MW_ROOT).Path.TrimEnd('\','/') + [IO.Path]::DirectorySeparatorChar
    foreach ($path in $RawDir, $output) {
        $full = [IO.Path]::GetFullPath($path, $PWD.Path).TrimEnd('\','/') + [IO.Path]::DirectorySeparatorChar
        if ($full.StartsWith($root, [StringComparison]::OrdinalIgnoreCase)) { throw "Invalid output path $path" }
    }
}
if ($Mode -in 'previous','updated') {
    if (!$env:NFS_MW_ROOT) { throw 'Set NFS_MW_ROOT to the local game installation.' }
    $exe = if ($Mode -eq 'previous') { $Previous } else { $Updated }
    $binary = (Get-FileHash -LiteralPath $exe).Hash
    if ($Mode -eq 'previous' -and $binary -ne $saved.shops.executableSHA256) {
        throw 'Use the same graphics example that captured districts/updated.json.'
    }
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
        foreach ($view in $views) {
            $name = $view.name
            if ($Locations -and $name -notin $Locations) { continue }
            if ($Mode -eq 'previous' -and $saved.ContainsKey($name)) { continue }
            $env:ROCKPORT_CAPTURE_SITE = $view.spawn
            $env:ROCKPORT_CAPTURE_VIEW = $view.camera
            $env:ROCKPORT_CAPTURE_HOUR = $view.hour
            $dir = Join-Path $RawDir "$Mode/$name"
            New-Item -ItemType Directory -Force -Path $dir | Out-Null
            Write-Host "Capturing $($view.title) ($Mode)"
            & $exe $dir --environment remastered 2> "$dir/log.txt"
            if ($LASTEXITCODE -ne 0) {
                Get-Content "$dir/log.txt" -Tail 4 | Write-Warning
                throw "Capture failed for $name. See $dir/log.txt"
            }
            [ordered]@{ executable = $binary; view = $view; png = (Get-FileHash "$dir/street.png").Hash } |
                ConvertTo-Json | Set-Content "$dir/pose.json" -Encoding utf8
        }
    } finally {
        foreach ($key in $old.Keys) {
            if ($null -eq $old[$key]) { Remove-Item -LiteralPath "Env:ROCKPORT_$key" -ErrorAction SilentlyContinue }
            else { [Environment]::SetEnvironmentVariable("ROCKPORT_$key", $old[$key]) }
        }
    }
    if ($Locations) {
        Write-Host "Recorded selected views in $RawDir. Use -Mode baseline or -Mode gallery to publish the full set."
        return
    }
}

function Read-Field([string]$Text, [string]$Pattern) {
    if ($Text -match $Pattern) { return $Matches[1] }
    throw "Missing $Pattern in $dir"
}

function Read-Frame($Side, $View) {
    $name = $View.name
    if ($Side -eq 'previous' -and $saved.ContainsKey($name)) {
        $record = $saved[$name].PSObject.Copy()
        $record | Add-Member image "../districts/updated/$name.png"
        return $record
    }
    $dir = Join-Path $RawDir "$Side/$name"
    $pose = Get-Content "$dir/pose.json" -Raw | ConvertFrom-Json
    foreach ($key in 'name','sector','spawn','camera','hour') {
        if ($pose.view.$key -cne $View.$key) { throw "Unexpected $key in $dir" }
    }
    $streaming = Get-Content "$dir/street-streaming.txt" -Raw
    if ($streaming -notmatch 'Pending upload sectors: 0\b' -or
        (Select-String -Quiet -LiteralPath "$dir/driving-streaming-telemetry.log" -Pattern 'asset error')) {
        throw "Unsettled or missing assets in $dir"
    }
    $info = Get-Content "$dir/street.txt" -Raw
    $stats = Get-Content "$dir/street-render.txt" -Raw
    [pscustomobject]@{
        name = $name; title = $View.title; sector = $View.sector
        time = [timespan]::FromHours([double]$View.hour).ToString('hh\:mm')
        settings = Get-Content "$dir/environment.json" -Raw | ConvertFrom-Json
        spawn = $View.spawn; camera = $View.camera
        adapter = Read-Field $info 'GPU: AdapterInfo \{ name: "([^"]+)"'
        projection = Read-Field $info 'View-projection \(column-major\): (\[[^\r\n]+\])'
        car = Read-Field (Get-Content "$dir/street-vehicle.txt" -Raw) '(position=.+?,yaw=.+?),'
        sectors = Read-Field $streaming 'Sector IDs: (\[[^\r\n]+\])' | ConvertFrom-Json
        library = Read-Field (Get-Content "$dir/log.txt" -Raw) '(Rockport environment: \d+ surfaces[^\r\n]+)'
        executableSHA256 = $pose.executable; pngSHA256 = $pose.png
        visibleTriangles = [int](Read-Field $stats 'Visible triangles: (\d+)')
        visibleMeshes = [int](Read-Field $stats 'Visible meshes: (\d+)')
        streamedBytes = [long](Read-Field $streaming 'overhead\): (\d+)')
        image = "$Side/$name.png"
    }
}

function Test-Frame($Frame, $View, $Png) {
    $s = $Frame.settings
    if ($s.active -ne 'remastered' -or $s.quality -ne 'balanced' -or $s.wetness -ne 0 -or
        $s.width -ne 1920 -or $s.height -ne 1080 -or $s.hour -ne $View.hour -or
        $Frame.sector -notin $Frame.sectors -or $Frame.executableSHA256 -notmatch '^[0-9a-f]{64}$' -or
        $Frame.pngSHA256 -ne (Get-FileHash -LiteralPath $Png).Hash) {
        throw "Bad settings, missing sector or changed data for $Png"
    }
    $header = Get-Content -LiteralPath $Png -AsByteStream -TotalCount 24
    $w = [Net.IPAddress]::NetworkToHostOrder([BitConverter]::ToInt32($header,16))
    $h = [Net.IPAddress]::NetworkToHostOrder([BitConverter]::ToInt32($header,20))
    if ($w -ne 1920 -or $h -ne 1080) { throw "Wrong image size in $Png" }
}

function New-ComparisonHtml($Before, $After) {
    # Reuse the existing district viewer, including its accessible slider,
    # keyboard navigation and full-resolution image links.
    $html = Get-Content "$districts/index.html" -Raw
    $oldData = [regex]::Match($html,'(?m)^const data = \{[^\r\n]+\};').Value
    $oldPath = "'previous/'+v.name+'.png'"
    if (!$oldData -or !$html.Contains($oldPath) -or !$html.Contains("openView(0);")) {
        throw 'Unrecognized district viewer. Check the shared gallery template.'
    }
    $data = @{ views = @(for ($i=0; $i -lt $After.Count; $i++) {
        $a = $Before[$i]
        $b = $After[$i]
        [ordered]@{
            name = $b.name; title = $b.title; time = $b.time; sector = $b.sector
            previous = $a.image
            triangles = @($a.visibleTriangles, $b.visibleTriangles)
            meshes = @($a.visibleMeshes, $b.visibleMeshes)
            payload = @($a.streamedBytes, $b.streamedBytes)
        }
    }) }
    $html = $html.Replace($oldData, "const data = $($data | ConvertTo-Json -Depth 5 -Compress);")
    $html = $html.Replace($oldPath,'v.previous').Replace('repeat(8,',"repeat($($After.Count),")
    $html = $html.Replace('Buildings and vegetation','Rooftops, facades and woodland')
    $html = $html.Replace('Keep both PNG folders beside this page.','Keep the shells and districts folders together.')
    $html = $html.Replace('</style>', @'
.stats{display:flex;flex-wrap:wrap;gap:12px 32px;padding:14px 0 0;border-top:1px solid var(--edge)}
.stats b{display:block;font-weight:500;color:var(--ink);font-variant-numeric:tabular-nums}
.stats b strong{color:var(--orange);font-weight:500}
</style>
'@)
    $html = $html.Replace('</nav>', @'
</nav>
    <div class="stats" aria-label="Previous and updated counts">
        <span><small>Visible triangles</small><b id="triangles"></b></span>
        <span><small>Visible meshes</small><b id="meshes"></b></span>
        <span><small>Streamed GPU payload</small><b id="payload"></b></span>
    </div>
'@)
    $html = $html.Replace('const v = data.views[current];', @'
const v = data.views[current];
    for(const field of ['triangles','meshes','payload']) {
        const [a,b] = v[field].map(x=>field==='payload' ? (x/1048576).toFixed(1)+' MiB' : x.toLocaleString('en-US'));
        const value = document.createElement('strong');
        value.textContent = b;
        $(field).replaceChildren(a+' → ',value);
    }
'@)
    $html.Replace('openView(0);',"openView(Math.max(0,data.views.findIndex(v=>'#'+v.name===location.hash)));")
}

New-Item -ItemType Directory -Force -Path $output | Out-Null
$side = if ($Mode -in 'previous','baseline') { 'previous' } else { 'updated' }
$frames = @(foreach ($view in $views) {
    $frame = Read-Frame $side $view
    $path = if ($frame.image.StartsWith('../')) { "$output/$($frame.image)" }
            else { "$RawDir/$side/$($frame.name)/street.png" }
    Test-Frame $frame $view $path
    $frame
})
if (($frames.executableSHA256 | Sort-Object -Unique).Count -ne 1 -or
    ($frames.library | Sort-Object -Unique).Count -ne 1) { throw "Mixed builds or libraries within $side" }
if ($side -eq 'updated') {
    $before = Get-Content "$output/previous.json" -Raw | ConvertFrom-Json
    if ($before.Count -ne $frames.Count) { throw 'Different number of cameras' }
    for ($i=0; $i -lt $frames.Count; $i++) {
        $a = $before[$i]
        $b = $frames[$i]
        Test-Frame $a $views[$i] "$output/$($a.image)"
        foreach ($key in 'name','sector','time','spawn','camera','adapter','projection','car','sectors') {
            if (($a.$key -join ',') -cne ($b.$key -join ',')) { throw "$key mismatch at $($a.name)" }
        }
    }
}
New-Item -ItemType Directory -Force -Path "$output/$side" | Out-Null
foreach ($frame in $frames) {
    if ($frame.image.StartsWith('../')) { continue }
    Copy-Item -LiteralPath "$RawDir/$side/$($frame.name)/street.png" -Destination "$output/$($frame.image)"
}
$frames | ConvertTo-Json -Depth 5 | Set-Content "$output/$side.json" -Encoding utf8
Write-Host "Validated $($frames.Count) $side frames in $output/$side.json."
if ($side -eq 'previous') { return }
New-ComparisonHtml $before $frames | Set-Content "$output/index.html" -Encoding utf8
Write-Host "Published $($frames.Count) matched pairs in $output/index.html."
