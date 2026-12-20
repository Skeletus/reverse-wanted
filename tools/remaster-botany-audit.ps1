# PowerShell 7. Compare every previously unresolved scene placement against
# the changed render draws and check row coverage on the same sector sample.
param(
    [string]$Executable = 'target/release/examples/environment_geometry.exe',
    [string]$Output = 'target/botany-audit'
)
$ErrorActionPreference = 'Stop'
$previous = Import-Csv 'analysis/remaster/shells/evidence/remaining.tsv' -Delimiter ([char]9)
if ($previous.Count -ne 100) { throw 'Missing the previous 100 placement IDs' }
New-Item -ItemType Directory -Force -Path $Output | Out-Null
$saved = $env:ROCKPORT_ENVIRONMENT
try {
    $env:ROCKPORT_ENVIRONMENT = 'remastered'
    & $Executable --buildings "$Output/buildings.tsv" --remaining "$Output/remaining.tsv" > "$Output/geometry.tsv"
    if ($LASTEXITCODE -ne 0) { throw 'Geometry scan failed' }
} finally {
    $env:ROCKPORT_ENVIRONMENT = $saved
}
$geometry = Import-Csv "$Output/geometry.tsv" -Delimiter ([char]9)
if ($geometry.Count -ne 605 -or ($geometry.sector | Sort-Object -Unique).Count -ne 605) {
    throw 'Incomplete sector coverage'
}
foreach ($sector in $geometry) {
    if ([int]$sector.xb_remaining_placements -or [int]$sector.remaining_row_draws -or
        $sector.xb_shell_placements -ne $sector.building_placements -or
        [int]$sector.stand_trunk_vertices -ne 15 * [int]$sector.row_sites -or
        [int]$sector.botanical_sites -ne ([int]$sector.maple_sites + [int]$sector.poplar_sites + [int]$sector.evergreen_sites)) {
        throw "Inconsistent coverage in sector $($sector.sector)"
    }
}
function Get-PlacementKey($Entry) {
    "$($Entry.sector)/$($Entry.scene)/$($Entry.placement)/$($Entry.solid)"
}
$index = @{}
foreach ($entry in $previous) {
    $index.Add((Get-PlacementKey $entry), $entry.category)
}
$rebuilt = foreach ($draw in Import-Csv "$Output/buildings.tsv" -Delimiter ([char]9)) {
    $key = Get-PlacementKey $draw
    if (!$index.ContainsKey($key)) { continue }
    if ([int]$draw.final_triangles -le [int]$draw.original_triangles -or [int]$draw.added_vertices -lt 1 -or
        (($index[$key] -eq 'movable') -ne ($draw.pose -in 'breaker','m63'))) {
        throw "Missing geometry or changed pose ownership on $key"
    }
    $draw | Add-Member category $index[$key] -PassThru
    $index.Remove($key)
}
if ($index.Count) { throw "Missing placements: $($index.Keys -join ', ')" }
$rebuilt | Export-Csv "$Output/rebuilt.tsv" -Delimiter ([char]9) -UseQuotes AsNeeded
foreach ($field in 'building_placements','xb_shell_placements','botanical_draws','botanical_sites','row_sites','bare_sites','moving_sites') {
    Write-Host "$field = $(($geometry | Measure-Object $field -Sum).Sum)"
}
Write-Host "Verified $($rebuilt.Count) previously unresolved placements in $($geometry.Count) sectors"
