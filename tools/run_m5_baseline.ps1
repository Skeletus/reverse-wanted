$ErrorActionPreference = 'Stop'
$workspace = Split-Path -Parent $PSScriptRoot
Push-Location -LiteralPath $workspace
try {
    New-Item -ItemType Directory -Force analysis/m5/baseline | Out-Null
    foreach ($scenario in @('acceleration', 'braking', 'circle', 'steering', 'cornering')) {
        cargo run -p nfsmw-vehicle --example handling_trace --offline -- $scenario > "analysis/m5/baseline/$scenario.csv"
        if ($LASTEXITCODE -ne 0) { throw "Trace failed: $scenario" }
        python tools/compare_handling.py "analysis/m5/baseline/$scenario.csv" --output "analysis/m5/baseline/$scenario.json"
        if ($LASTEXITCODE -ne 0) { throw "Metrics failed: $scenario" }
    }
    python -m unittest discover -s tools -p test_compare_handling.py
    if ($LASTEXITCODE -ne 0) { throw 'Comparison tests failed' }
} finally {
    Pop-Location
}
