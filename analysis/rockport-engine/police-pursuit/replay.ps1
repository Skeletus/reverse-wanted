param(
    [Parameter(Mandatory)][string]$GameRoot,
    [Parameter(Mandatory)][string]$OutputDirectory
)

$ErrorActionPreference = 'Stop'
$destination = [IO.Directory]::CreateDirectory($OutputDirectory).FullName
$previousGameRoot = $env:NFS_MW_ROOT
$env:NFS_MW_ROOT = (Resolve-Path -LiteralPath $GameRoot).Path
$tests = [ordered]@{
    'drive::police_trace_replay::installed_recorded_pursuit' = 'rust-recorded-pursuit.csv'
    'drive::police_trace_replay::installed_original_pursuit_commands' = 'rust-original-commands.csv'
    'drive::police_trace_replay::installed_original_pursuit_states' = 'rust-original-states.csv'
    'drive::police_trace_replay::installed_four_cruiser_pursuit_states' = 'rust-four-cruiser-states.csv'
    'drive::installed_ambient_police_admission_and_initiation' = 'rust-ambient.csv'
}
Push-Location (Join-Path $PSScriptRoot '../../..')
try {
    $build = & cargo test --offline -p rockport-runtime --lib --no-run --message-format=json
    if ($LASTEXITCODE -ne 0) { throw "Could not build rockport-runtime tests" }
    $binary = $build | ForEach-Object { ConvertFrom-Json $_ } |
        Where-Object { $_.reason -eq 'compiler-artifact' -and $_.target.name -eq 'rockport_runtime' -and $_.executable } |
        Select-Object -ExpandProperty executable -Last 1
    if (-not $binary) { throw "Cargo did not return the runtime test executable" }
    foreach ($name in $tests.Keys) {
        $lines = & $binary $name --ignored --exact --nocapture 2>&1 |
            ForEach-Object ToString
        if ($LASTEXITCODE -ne 0 -or -not ($lines -match '^test result: ok\. 1 passed')) {
            throw ($lines -join [Environment]::NewLine)
        }
        $file = Join-Path $destination $tests[$name]
        if ($name -like '*installed_ambient*') {
            $header = 'fixture,tick,police_mps,target_mps,gap_m,throttle,brake,steer,gear,goal_lane,state'
            $rows = @($lines -match '^ambient,' | ConvertFrom-Csv -Header $header.Split(','))
            if ($rows.Count -ne 10) { throw "Incomplete ambient trace in $name" }
            $rows | Select-Object @{n='simulation_s';e={[double]$_.tick / 120}},tick,police_mps,target_mps,gap_m,throttle,brake,steer,gear,goal_lane,state |
                Export-Csv -NoTypeInformation -UseQuotes AsNeeded -LiteralPath $file
            $lines -match '^Ambient getaway'
        } elseif ($name -like '*_four_cruiser_pursuit_states') {
            $header = $lines -match '^pose_timestamp_ms,' | Select-Object -First 1
            $rows = @($lines -match '^[0-9]{6},')
            if (-not $header -or $rows.Count -ne 75 -or $rows[-1] -notmatch '^336748,') {
                throw "Incomplete four-cruiser replay in $name"
            }
            @($header) + $rows | Set-Content -LiteralPath $file
            $rows[-1]
        } else {
            $rows = @($lines -match '^(pose_timestamp_ms|original_timestamp_ms|[0-9]{6}),')
            $expected = if ($name -like '*_states') { 7 } else { 8 }
            if ($rows.Count -ne $expected -or $rows[-1] -notmatch '^308031,') { throw "Incomplete trace in $name" }
            $rows | Set-Content -LiteralPath $file
            $rows[-1]
        }
    }
} finally {
    Pop-Location
    $env:NFS_MW_ROOT = $previousGameRoot
}
