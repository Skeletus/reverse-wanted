# Compare captures produced by the commands in README.md. PowerShell 7.
param([string]$RawDir = 'target/remaster-physics')
$ErrorActionPreference = 'Stop'
$results = [Collections.Generic.List[object]]::new()
function Compare-Trace([string]$Name, [string[]]$Current, [string[]]$Remastered, [int]$Async) {
    if ($Current.Count -ne $Remastered.Count) { throw "Length mismatch for $Name" }
    for ($i=0; $i -lt $Current.Count; $i++) {
        if ($Current[$i] -cne $Remastered[$i]) { throw "Physics mismatch at $Name row $i" }
    }
    $results.Add([pscustomobject]@{
        fixture = $Name
        matchingRows = $Current.Count
        asynchronousDifferences = $Async
        commonSHA256 = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData(
            [Text.Encoding]::UTF8.GetBytes([string]::Join([char]10, $Current))))
    })
}
foreach ($mode in 'current','remastered') {
    if ((Get-Item "$RawDir/$mode/asset-errors.txt").Length) { throw "Asset failures in $mode" }
    foreach ($prefix in '', 'drive-') {
        $loaded = Select-String -Quiet -LiteralPath "$RawDir/$prefix$mode-errors.txt" -Pattern 'Rockport environment: \d+ surfaces'
        if ([bool]$loaded -ne ($mode -eq 'remastered')) { throw "Unexpected material bank in $prefix$mode" }
    }
}
$layers = Get-Content "$RawDir/current/asset-layers.csv" | Select-Object -Skip 1
Compare-Trace 'source-layers' $layers (Get-Content "$RawDir/remastered/asset-layers.csv" | Select-Object -Skip 1) 0
$paired = foreach ($line in Get-Content "$PSScriptRoot/checkpoints.tsv") {
    if ($line.StartsWith('#')) { continue }
    $name = ($line -split '\t')[0]
    $a = Get-Content "$RawDir/current/$name-physical.csv"
    $b = Get-Content "$RawDir/remastered/$name-physical.csv"
    if ($a.Count -ne 721 -or $b.Count -ne 721 -or $a[0] -cne $b[0] -or
        ($a[0] -split ',')[9] -ne 'stream_ready') { throw "Unexpected trace for $name" }
    $first = @()
    $second = @()
    $async = 0
    for ($i=1; $i -le 720; $i++) {
        $x = $a[$i] -split ','
        $y = $b[$i] -split ','
        if ($x.Count -ne 18 -or $y.Count -ne 18 -or [int]$x[0] -ne $i-1) { throw "Malformed record $i" }
        $first += ($x[0..8]+$x[10..17]) -join ','
        $second += ($y[0..8]+$y[10..17]) -join ','
        if ($x[9] -cne $y[9]) { $async++ }
        "$name,$($first[-1]),$($x[9]),$($y[9])"
    }
    Compare-Trace $name $first $second $async
}
function Compare-Drive([string]$Name, [string[]]$Current, [string[]]$Remastered, [int]$Count) {
    if ($Current.Count -ne $Count -or $Remastered.Count -ne $Count) { throw "Unexpected length for $Name" }
    $async = 0
    $tail = ',resident=\d+,loads=\d+,unloads=\d+,stream_error=None,bytes=\d+,wanted=\d+,pending=(?:None|Some\(\d+\))$'
    for ($i=0; $i -lt $Count; $i++) {
        if ($Current[$i] -notmatch $tail -or $Remastered[$i] -notmatch $tail) { throw "Streaming error at $Name row $i" }
        if ($Current[$i] -cne $Remastered[$i]) { $async++ }
    }
    Compare-Trace $Name ($Current -replace $tail,'') ($Remastered -replace $tail,'') $async
}
$a = Get-Content "$RawDir/drive-current/driving-telemetry.log" | Select-Object -Skip 1
$b = Get-Content "$RawDir/drive-remastered/driving-telemetry.log" | Select-Object -Skip 1
Compare-Drive 'desktop' $a $b 1560
$a = Get-ChildItem "$RawDir/drive-current" -Filter '*-vehicle.txt' | Sort-Object Name
$snapshots = foreach ($file in $a) {
    $record = (Get-Content $file.FullName -Raw).Trim()
    $other = (Get-Content "$RawDir/drive-remastered/$($file.Name)" -Raw).Trim()
    Compare-Drive ($file.Name -replace '-vehicle.txt$','') $record $other 1
    "$($file.Name),$(($record -split ',collision_steps=')[0] -replace '\w+=','')"
}
if ($snapshots.Count -ne 7) { throw 'Missing desktop checkpoints' }
$results | Export-Csv "$PSScriptRoot/comparison.csv"
@('fixture,tick,x,y,z,speed_mps,grounded,invalid_queries,boundary,obstacle,w0_contact_y,w1_contact_y,w2_contact_y,w3_contact_y,w0_material,w1_material,w2_material,w3_material,current_ready,remastered_ready') + $paired |
    Set-Content -Encoding utf8 "$PSScriptRoot/contacts.csv"
@('capture,t,position,yaw,speed_kmh,gear,rpm,steer,pitch,roll,grounded,wall,boundary,throttle,brake,handbrake') + $snapshots |
    Set-Content -Encoding utf8 "$PSScriptRoot/desktop.csv"
