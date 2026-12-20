# Compare two Remastered builds at identical camera poses. Run in PowerShell 7
# from the workspace root. Reuse botany pass images at unchanged cameras.
# -Mode previous captures the baseline with the archived build and original
# material pack. -Mode updated captures and publishes the matched gallery.
# -Locations is a preview only. -Mode baseline and -Mode gallery validate and
# publish the respective full sets from existing files without rendering.
param(
    [ValidateSet('previous','updated','baseline','gallery')][string]$Mode = 'updated',
    [string]$Previous = 'target/surfaces-baseline/graphics.exe',
    [string]$Updated = 'target/release/examples/graphics.exe',
    [string]$RawDir = 'target/surfaces-baseline/captures',
    [string[]]$Locations
)
$ErrorActionPreference = 'Stop'
$output = 'analysis/remaster/surfaces'
$botany = 'analysis/remaster/botany'
$baselineManifest = 'DF0069EBB3AB323330426A5F7A72DFB68760E14A7A6542A44A681B9339853B87'
$saved = @{}
foreach ($entry in Get-Content "$botany/updated.json" -Raw | ConvertFrom-Json) {
    $saved[$entry.name] = $entry
}
function New-View($Name,$Title,$From,$Camera,$Sector,$Spawn) {
    $source = $saved[$From]
    if (!$source) { throw "Missing camera $From" }
    [pscustomobject]@{
        name=$Name; title=$Title; sector=($Sector ?? $source.sector); spawn=($Spawn ?? $source.spawn)
        camera=($Camera ?? $source.camera); hour=$source.settings.hour
    }
}
$views = @(
    New-View roots 'College tree base' campus '326.8 171.2 -2561.2 328.9 169.95 -2562.6'
    New-View maple 'Maple roots' branches '905.8 154.2 -2632 902.2 154.3 -2638.2'
    New-View conifer 'Cedar bark' cedar '3467.6 95.4 -2092.7 3473.1 93.1 -2096.6'
    New-View branches 'Maple forks' branches
    New-View campus 'College canopy' campus
    New-View shops 'College storefronts' sashes '323 173.7 -2555.1 339 174.2 -2556'
    New-View sashes 'Upper windows' sashes
    New-View house 'Clapboard siding' dormers '906 158.2 -2619 915.2 157.8 -2630.85'
    New-View dormers 'Dormers and eaves' dormers
    New-View arches 'East Park brick' campus '2260 107 29.8 2270.65 107.5 46.72' 256 '2303.459 104 20.137 1'
    New-View warehouse 'Industrial waterfront' campus '3109 22 -487 3140 31 -489' 1660 '3128.6667 21 -470.04166 -1.5'
    New-View coast 'Beach cabins' gate '4836.8 11.8 -980 4826.4 10.8 -972'
)
$subjects = @{
    roots = @{169 = '129:30'}
    maple = @{144 = '104:16'}
    conifer = @{1762 = '1722:5'}
    branches = @{144 = '104:16'}
    campus = @{169 = '129:30'}
    shops = @{141 = '101:53'; 169 = '129:144'}
    sashes = @{141 = '101:53'}
    house = @{144 = '104:90'}
    dormers = @{144 = '104:90'}
    arches = @{256 = '216:155'}
    warehouse = @{1660 = '1620:167,177'}
    coast = @{1665 = '1625:177,178'}
}
# Areas of interest measured on the baseline images, in source pixels.
# These also give a keyboard user the same starting detail as a pointer user.
$details = @{
    roots     = @(952, 787, 'The trunk meets brick paving outside the College shops.')
    maple     = @(995, 535, 'The maple flares into a mossy base above the grass.')
    conifer   = @(980, 703, 'The cedar stands on a slope between moss and exposed soil.')
    branches  = @(942, 557, 'Thick maple limbs divide into smaller branches beneath the canopy.')
    campus    = @(942, 696, 'Three slender forks cross a row of weathered storefronts.')
    shops     = @(859, 585, 'Striped awnings sit beneath a brick facade and painted trim.')
    sashes    = @(1107, 431, 'Pale window frames meet the mortar lines in shaded red brick.')
    house     = @(1170, 522, 'Painted siding runs behind the shutters, balcony and porch pillars.')
    dormers   = @(1100, 315, 'Dormer trim meets rows of roof shingles above the eaves.')
    arches    = @(980, 561, 'Arched windows interrupt the sunlit brickwork at East Park.')
    warehouse = @(918, 523, 'Dark brick meets stained concrete and metal window frames.')
    coast     = @(1020, 489, 'Shingled roofs cast shadows over blue siding and narrow windows.')
}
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
    if ($Mode -eq 'previous' -and $binary -ne $saved.campus.executableSHA256) {
        throw 'Use the same graphics example that captured botany/updated.json.'
    }
    $manifest = (Get-FileHash .rockport/environment/manifest.json).Hash
    if ($Mode -eq 'previous' -and $manifest -ne $baselineManifest) {
        throw 'The material pack differs from the archived baseline. Use -Mode baseline to validate existing captures.'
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
            if ((Get-FileHash .rockport/environment/manifest.json).Hash -ne $manifest) { throw 'Environment changed during capture' }
            [ordered]@{ manifest = $manifest; executable = $binary; view = $view; png = (Get-FileHash "$dir/street.png").Hash } |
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
        $record.image = "../botany/updated/$name.png"
        return $record
    }
    $dir = Join-Path $RawDir "$Side/$name"
    $pose = Get-Content "$dir/pose.json" -Raw | ConvertFrom-Json
    if ($pose.manifest -notmatch '^[0-9a-f]{64}$' -or
        ($Side -eq 'previous' -and $pose.manifest -ne $baselineManifest)) {
        throw "Unexpected material pack in $dir"
    }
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
        manifestSHA256 = $pose.manifest; executableSHA256 = $pose.executable; pngSHA256 = $pose.png
        visibleTriangles = [int](Read-Field $stats 'Visible triangles: (\d+)')
        visibleMeshes = [int](Read-Field $stats 'Visible meshes: (\d+)')
        streamedBytes = [long](Read-Field $streaming 'overhead\): (\d+)')
        image = "$Side/$name.png"
    }
}

function Test-Frame($Frame, $View, $Png) {
    $s = $Frame.settings
    foreach ($sector in $subjects[$View.name].Keys) {
        if ($sector -notin $Frame.sectors) { throw "Missing subject sector $sector in $Png" }
    }
    if ($s.active -ne 'remastered' -or $s.quality -ne 'balanced' -or $s.wetness -ne 0 -or
        $s.width -ne 1920 -or $s.height -ne 1080 -or $s.hour -ne $View.hour -or
        $Frame.camera -cne $View.camera -or $Frame.spawn -cne $View.spawn -or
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
    $html = Get-Content "analysis/remaster/districts/index.html" -Raw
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
            detail = $details[$b.name]
            close = @($a.close, $b.close)
            triangles = @($a.visibleTriangles, $b.visibleTriangles)
            meshes = @($a.visibleMeshes, $b.visibleMeshes)
            payload = @($a.streamedBytes, $b.streamedBytes)
        }
    }) }
    $html = $html.Replace($oldData, "const data = $($data | ConvertTo-Json -Depth 5 -Compress -EscapeHandling EscapeHtml);")
    $html = $html.Replace($oldPath,'v.previous').Replace('repeat(8,',"repeat($($After.Count),")
    $html = $html.Replace('Buildings and vegetation','Bark, roots and building surfaces')
    $html = $html.Replace('Keep both PNG folders beside this page.','Keep the surfaces and botany folders together.')
    $html = $html.Replace('<button id="expand">','<button id="detail" aria-pressed="false" aria-controls="stage">Actual size</button><button id="expand">')
    $html = $html.Replace('role="slider"', 'role="slider" aria-describedby="inspection tips"')
    $html = $html.Replace('<small>Drag the divider or use the arrow keys.</small>', '<small id="tips">Drag the divider or use the arrow keys.</small>')
    $html = $html.Replace('<div id="stage"', '<p id="inspection"></p><div id="stage"')
    $html = $html.Replace('</style>', @'
#inspection{font-size:15px;margin:0 0 12px;color:var(--ink)}
#stage.detail:not(:fullscreen) img{object-fit:none;object-position:var(--x) var(--y)}
#stage.detail:not(:fullscreen){cursor:ew-resize}
#detail[aria-pressed=true]{border-color:var(--orange);color:var(--orange)}
#tips{font-size:13px}
@media(max-width:680px){.tools button{min-height:40px}.controls small{order:3}.controls{gap:8px}}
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
        <span><small>Close tree crowns</small><b id="close"></b></span>
    </div>
'@)
    $html = $html.Replace('stage.onkeydown = e => {', @'
let focalX = 50, focalY = 50;
function positionDetail(x,y) {
    focalX = Math.max(0,Math.min(100,x));
    focalY = Math.max(0,Math.min(100,y));
    stage.style.setProperty('--x',focalX+'%');
    stage.style.setProperty('--y',focalY+'%');
}
function showDetail(active) {
    stage.classList.toggle('detail',active);
    $('detail').setAttribute('aria-pressed',active);
    $('tips').textContent = active
        ? 'Use arrows to compare and Shift + arrows to pan.'
        : 'Drag the divider or use the arrow keys.';
}
$('detail').onclick = () => showDetail(!stage.classList.contains('detail'));
stage.onkeydown = e => {
    if(e.shiftKey && stage.classList.contains('detail') && !document.fullscreenElement) {
        const move = {ArrowLeft:[-5,0],ArrowRight:[5,0],ArrowUp:[0,-5],ArrowDown:[0,5]}[e.key];
        if(move) {
            e.preventDefault();
            positionDetail(focalX+move[0],focalY+move[1]);
            return;
        }
    }
'@)
    $html = $html.Replace('const v = data.views[current];', @'
const v = data.views[current];
    $('inspection').textContent = v.detail[2];
    positionDetail(100*v.detail[0]/1920,100*v.detail[1]/1080);
    for(const field of ['triangles','meshes','payload','close']) {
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
    if (!$frame.image.StartsWith('../')) {
        $forest = Get-Content "$RawDir/$side/$($view.name)/street-trees.txt" -Raw
        $frame | Add-Member crowns ([int](Read-Field $forest 'Visible 3D crowns: (\d+)'))
        $frame | Add-Member close ([int](Read-Field $forest 'Close crowns: (\d+)'))
        $frame | Add-Member treeTriangles ([int](Read-Field $forest 'Branch and leaf triangles: (\d+)'))
        if ($frame.close -gt $frame.crowns -or $frame.treeTriangles -gt $frame.visibleTriangles) {
            throw "Invalid tree counts at $($view.name)"
        }
    }
    $frame | Add-Member -Force subjects @(foreach ($sector in $subjects[$view.name].Keys | Sort-Object) {
        [ordered]@{ sector = $sector; sceneAndPlacements = $subjects[$view.name][$sector] }
    })
    $path = if ($frame.image.StartsWith('../')) { "$output/$($frame.image)" }
            else { "$RawDir/$side/$($frame.name)/street.png" }
    Test-Frame $frame $view $path
    $frame
})
if (($frames.executableSHA256 | Sort-Object -Unique).Count -ne 1 -or
    (($frames | Where-Object manifestSHA256 | Select-Object -ExpandProperty manifestSHA256 | Sort-Object -Unique) | Measure-Object).Count -ne 1 -or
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
