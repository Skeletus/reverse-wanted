$ErrorActionPreference = 'Stop'
$workspace = Split-Path -Parent $PSScriptRoot
Push-Location -LiteralPath $workspace
try {
    if (-not $env:NFS_MW_ROOT) { throw 'Set NFS_MW_ROOT to the original game directory' }
    cargo run -p nfsmw-drive --offline -- --game-root $env:NFS_MW_ROOT --handling-scenarios analysis/m5/native-force-scenarios
    if ($LASTEXITCODE -ne 0) { throw 'Native force scenarios failed' }
    foreach ($scenario in @('acceleration','braking','circle','steering','cornering')) {
        python tools/compare_handling.py "analysis/m5/native-force-scenarios/$scenario.csv" --reference-rust "analysis/m5/integrated-scenarios/$scenario.csv" --output "analysis/m5/native-force-scenarios/$scenario.json"
        if ($LASTEXITCODE -ne 0) { throw "Force scenario metrics failed: $scenario" }
    }
} finally { Pop-Location }
