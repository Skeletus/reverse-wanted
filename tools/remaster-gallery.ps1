# Run from the workspace root with NFS_MW_ROOT set. Raw runs stay in target/.
# Build with cargo build --offline -p rockport-runtime --example graphics
param(
    [string]$OutputDir = 'analysis/remaster/gallery',
    [string]$RawDir = 'target/remaster-gallery',
    [string]$Executable = 'target/debug/examples/graphics.exe',
    [ValidateSet('both','current','remastered','gallery')][string]$Mode = 'both',
    [string[]]$Locations
)
$ErrorActionPreference = 'Stop'
$views = [ordered]@{
    # Description, spawn, inspection eye and target, local hour, wetness, benchmark
    street = @('College intersection','street',$null,'15.5','0',$true)
    shop = @('Brick and glass','street','323 173.7 -2555.1 339 174.2 -2556','15.5','0',$false)
    lane = @('Lane markings','street','353 167.6 -2491 351 165.9 -2494','15.5','0',$false)
    dusk = @('Wet paving at sunset','street',$null,'17.65','0.85',$true)
    night = @('Evening storefronts','street','323 173.7 -2555.1 339 174.2 -2556','21','0',$false)
    signs = @('Asylum Road','3376 87.8 -2002 -1.755','3372.92 89.05 -1997.72 3377.25 89.48 -2002.92','15.5','0',$false)
    tunnel = @('Highway 4','highway4-east','444 208 -1931 416 217 -1900','15','0',$false)
    junction = @('North Junction','2855 48.65 -2769.8 0.34','2863.1 49.3 -2704.6 2869.8 49.6 -2709.4','15.5','0',$false)
    highlands = @('Highlands','highlands','1547 234 -4432 1577 246 -4418','15.8','0',$true)
}
foreach ($name in $Locations) {
    if (!$views.Contains($name)) { throw "Unknown view $name. Choose from $($views.Keys -join ', ')." }
}
if (!$env:NFS_MW_ROOT -and $Mode -ne 'gallery') { throw 'Set NFS_MW_ROOT to the original game installation.' }
if ($env:NFS_MW_ROOT) {
    $gamePath = (Resolve-Path -LiteralPath $env:NFS_MW_ROOT).Path.TrimEnd('\','/') + [IO.Path]::DirectorySeparatorChar
    foreach ($path in @($OutputDir, $RawDir)) {
        $full = [IO.Path]::GetFullPath($path, $PWD.Path).TrimEnd('\','/') + [IO.Path]::DirectorySeparatorChar
        if ($full.StartsWith($gamePath, [StringComparison]::OrdinalIgnoreCase)) {
            throw "Keep output outside the game installation. Invalid path $path"
        }
    }
}
$modes = @('current', 'remastered')
$keys = @('ENVIRONMENT', 'ENVIRONMENT_SIZE', 'CAPTURE_SITE', 'CAPTURE_VIEW', 'CAPTURE_HOUR', 'CAPTURE_WETNESS',
    'CAPTURE_RESOLUTION', 'CAPTURE_QUALITY', 'DRIVE_FRAMES', 'GRAPHICS_BENCH', 'INSPECT_CAR',
    'INSPECT_ENVIRONMENT', 'COVER_DRIVE', 'START_KMH', 'ASSEMBLY_ONLY', 'INSPECT_GROUND')
$previous = @{}
try {
    foreach ($key in $keys) {
        $previous[$key] = [Environment]::GetEnvironmentVariable("ROCKPORT_$key")
        Remove-Item -LiteralPath "Env:ROCKPORT_$key" -ErrorAction SilentlyContinue
    }
    $env:ROCKPORT_CAPTURE_RESOLUTION = '1920x1080'
    $env:ROCKPORT_CAPTURE_QUALITY = 'balanced'
    foreach ($name in $views.Keys) {
        if ($Locations -and $name -notin $Locations) { continue }
        $title, $site, $view, $hour, $wet, $timed = $views[$name]
        $env:ROCKPORT_CAPTURE_SITE = $site
        $env:ROCKPORT_CAPTURE_VIEW = $view
        $env:ROCKPORT_CAPTURE_HOUR = $hour
        $env:ROCKPORT_CAPTURE_WETNESS = $wet
        $env:ROCKPORT_DRIVE_FRAMES = if ($name -eq 'street') { '240' } else { $null }
        foreach ($side in $modes) {
            if ($Mode -notin @('both', $side)) { continue }
            $env:ROCKPORT_ENVIRONMENT = $side
            $dir = Join-Path $RawDir "$side/$name"
            Write-Host "Capturing $title ($side)"
            if ($timed) {
                & "$PSScriptRoot/environment-memory.ps1" -Executable $Executable -OutputDir $dir | Out-Host
            } else {
                New-Item -ItemType Directory -Force -Path $dir | Out-Null
                & $Executable $dir 2> "$dir/log.txt"
                if ($LASTEXITCODE -ne 0) { throw "Capture failed. See $dir/log.txt" }
            }
        }
    }
} finally {
    foreach ($key in $previous.Keys) {
        if ($null -eq $previous[$key]) {
            Remove-Item -LiteralPath "Env:ROCKPORT_$key" -ErrorAction SilentlyContinue
        } else {
            [Environment]::SetEnvironmentVariable("ROCKPORT_$key", $previous[$key])
        }
    }
}
if ($Mode -eq 'current' -or ($Locations -and $Mode -ne 'gallery')) {
    Write-Host "Saved captures in $RawDir. Run -Mode gallery to publish after both sets are complete."
    return
}

function Read-CaptureField([string]$Report, [string]$Pattern) {
    if ($Report -match $Pattern) { return $Matches[1] }
    throw "Missing capture field $Pattern"
}

function Test-CaptureSize([string]$Path) {
    $file = [IO.File]::OpenRead((Resolve-Path -LiteralPath $Path).Path)
    try {
        $header = [byte[]]::new(24)
        if ($file.Read($header,0,24) -ne 24) { return $false }
        $width = [Net.IPAddress]::NetworkToHostOrder([BitConverter]::ToInt32($header,16))
        $height = [Net.IPAddress]::NetworkToHostOrder([BitConverter]::ToInt32($header,20))
        return $width -eq 1920 -and $height -eq 1080
    } finally {
        $file.Dispose()
    }
}

$records = @()
$evidence = @()
$timings = @()
$driving = @()
foreach ($name in $views.Keys) {
    $title, $site, $view, $hour, $wet, $timed = $views[$name]
    $minutes = [math]::Round([double]$hour * 60)
    $records += [pscustomobject]@{
        name = $name; title = $title; wet = [double]$wet
        time = '{0:00}:{1:00}' -f [math]::Floor($minutes/60), ($minutes % 60)
    }
    $baseline = $null
    foreach ($side in $modes) {
        $dir = Join-Path $RawDir "$side/$name"
        $config = Get-Content "$dir/environment.json" -Raw | ConvertFrom-Json
        if (!(Test-CaptureSize "$dir/street.png")) { throw "Expected 1920x1080 PNG in $dir" }
        if ($side -eq 'remastered') {
            $config | Add-Member -NotePropertyName library -NotePropertyValue (
                Read-CaptureField (Get-Content "$dir/log.txt" -Raw) '(Rockport environment: \d+ surfaces[^\r\n]+)'
            )
        }
        if ($config.active -ne $side -or $config.width -ne 1920 -or $config.height -ne 1080 -or
            $config.quality -ne 'balanced' -or $config.hour -ne $hour -or $config.wetness -ne [double]$wet) {
            throw "Unexpected environment, resolution or lighting in $dir"
        }
        $camera = Get-Content "$dir/street.txt" -Raw
        $stream = Get-Content "$dir/street-streaming.txt" -Raw
        $render = Get-Content "$dir/street-render.txt" -Raw
        $vehicle = Get-Content "$dir/street-vehicle.txt" -Raw
        $telemetry = Get-Content "$dir/driving-streaming-telemetry.log" -Raw
        if ($stream -notmatch 'Pending upload sectors: 0\b' -or $telemetry -match 'asset error') {
            throw "Streaming failed to settle at $dir"
        }
        $identity = [ordered]@{
            gpu = Read-CaptureField $camera 'GPU: AdapterInfo \{ name: "([^"]+)"'
            camera = Read-CaptureField $camera '(View-projection[^\r\n]+)'
            sectors = Read-CaptureField $stream '(Sector IDs[^\r\n]+)'
            pose = Read-CaptureField $vehicle '(position=.+?,yaw=.+?),'
        }
        $match = $identity | ConvertTo-Json -Compress
        if ($baseline -and $baseline -cne $match) { throw "Camera, GPU, sectors or vehicle mismatch at $name" }
        $baseline = $match
        $evidence += [pscustomobject]@{
            view = $name; mode = $side; capture = $config; identity = $identity
            triangles = [int](Read-CaptureField $render 'Visible triangles: (\d+)')
            draws = [int](Read-CaptureField $render 'Visible meshes: (\d+)')
            streamedBytes = [long](Read-CaptureField $stream 'overhead\): (\d+)')
            readyMs = [double](Read-CaptureField $telemetry 'ready_ms=([\d.]+)')
        }
        if ($timed) {
            $latency = Get-Content "$dir/street-latency.txt" -Raw
            $gpu = Get-Content "$dir/street-gpu.txt" -Raw
            $memory = Import-Csv "$dir/gpu-memory.csv"
            $vram = $memory | Measure-Object DedicatedMiB -Average -Maximum
            $timings += [pscustomobject]@{
                view = $name; mode = $side
                frames = [int](Read-CaptureField $latency 'frames=(\d+)')
                meanMs = [double](Read-CaptureField $latency 'mean_ms=([\d.]+)')
                p95Ms = [double](Read-CaptureField $latency 'p95_ms=([\d.]+)')
                gpuMs = [double](Read-CaptureField $gpu 'mean_ms=([\d.]+)')
                gpuP95Ms = [double](Read-CaptureField $gpu 'p95_ms=([\d.]+)')
                processMiB = [math]::Round($vram.Average,2)
                peakMiB = [math]::Round($vram.Maximum,2)
                samples = $vram.Count
                streamedMiB = [math]::Round($evidence[-1].streamedBytes / 1MB,2)
                readyMs = $evidence[-1].readyMs
            }
        }
        if ($name -eq 'street') {
            $drive = Import-Csv "$dir/street-approach.csv"
            if ($drive.Count -ne 240) { throw "Expected 240 driving samples in $dir" }
            if ($side -eq 'current') {
                $referenceDrive = $drive
            } elseif (Compare-Object $referenceDrive $drive -Property frame,kmh,eye_x,eye_y,eye_z) {
                throw 'Driving speed or camera paths differ. Check the raw approach data.'
            }
            $intervals = @($drive | ForEach-Object { [double]$_.frame_ms } | Sort-Object)
            $driving += [pscustomobject]@{
                mode = $side; frames = $drive.Count
                meanMs = [math]::Round(($intervals | Measure-Object -Average).Average,3)
                p95Ms = $intervals[[int][math]::Floor($drive.Count * 0.95)]
                worstMs = $intervals[-1]
                peakKmh = ($drive | Measure-Object kmh -Maximum).Maximum
                uploads = ($drive | Measure-Object uploads -Sum).Sum
            }
        }
    }
}

# Only publish original engine PNGs after every pair has passed the checks.
foreach ($side in $modes) {
    $destination = Join-Path $OutputDir $side
    New-Item -ItemType Directory -Force -Path $destination | Out-Null
    foreach ($name in $views.Keys) {
        Copy-Item -LiteralPath "$RawDir/$side/$name/street.png" -Destination "$destination/$name.png"
        if ($views[$name][5]) {
            Copy-Item -LiteralPath "$RawDir/$side/$name/gpu-memory.csv" -Destination "$destination/$name-memory.csv"
        }
    }
    Copy-Item -LiteralPath "$RawDir/$side/street/street-approach.csv" -Destination "$destination/drive.csv"
}
$evidence | ConvertTo-Json -Depth 5 | Set-Content -Encoding utf8 "$OutputDir/checks.json"
$timings | Export-Csv "$OutputDir/benchmarks.csv"
$driving | Export-Csv "$OutputDir/driving.csv"
$data = @{ views = $records; timings = $timings; drive = $driving; gpu = $evidence[0].identity.gpu }
$template = Get-Content "$PSScriptRoot/remaster-gallery.html" -Raw
$template.Replace('/*CAPTURE_DATA*/', ($data | ConvertTo-Json -Depth 5 -Compress)) |
    Set-Content -Encoding utf8 "$OutputDir/index.html"
Write-Host "Published $($views.Count) matched views in $OutputDir/index.html"
