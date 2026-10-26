$ErrorActionPreference = 'Stop'
$workspace = Split-Path -Parent $PSScriptRoot
Push-Location -LiteralPath $workspace
try {
    New-Item -ItemType Directory -Force analysis/m5/integrated-scenarios | Out-Null
    foreach ($scenario in @('acceleration', 'braking', 'circle', 'steering', 'cornering')) {
        cargo run -p nfsmw-vehicle --example handling_trace --offline -- $scenario --integrated | Out-File -Encoding ascii "analysis/m5/integrated-scenarios/$scenario.csv"
        if ($LASTEXITCODE -ne 0) { throw "Integrated trace failed: $scenario" }
        python tools/compare_handling.py "analysis/m5/integrated-scenarios/$scenario.csv" --reference-rust "analysis/m5/baseline/$scenario.csv" --output "analysis/m5/integrated-scenarios/$scenario.json"
        if ($LASTEXITCODE -ne 0) { throw "Integrated metrics failed: $scenario" }
    }
} finally { Pop-Location }
