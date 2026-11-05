param(
    [Parameter(Mandatory=$true)][string]$OutputDirectory,
    [string]$Executable = '.\target\debug\examples\m63_destruction_scenarios.exe',
    [int]$Side = 1,
    [switch]$Resume
)
$ErrorActionPreference = 'Stop'
if ($Side -ne 1 -and $Side -ne -1) { throw 'Side must be +1 or -1' }
if ((Test-Path -LiteralPath $OutputDirectory) -and -not $Resume) { throw 'OutputDirectory must be new unless resuming' }
if (-not (Test-Path -LiteralPath $OutputDirectory)) { New-Item -ItemType Directory -Path $OutputDirectory | Out-Null }
$results = @()
foreach ($sector in @(757,771)) {
    foreach ($speed in @(0.36,60,120,180,220,250)) {
        foreach ($offset in @(-0.6,0,0.6)) {
            foreach ($control in @($false,$true)) {
                $label = "$sector-$speed-$offset-$Side-$control"
                $destination = Join-Path $OutputDirectory $label
                if ($Resume -and (Test-Path -LiteralPath (Join-Path $destination 'summary.json'))) { continue }
                if ($Resume -and (Test-Path -LiteralPath (Join-Path "$destination-retry" 'summary.json'))) { continue }
                if (Test-Path -LiteralPath $destination) { $destination = "$destination-retry" }
                $arguments = @($destination,$sector,$speed,$offset,$Side)
                if ($control) { $arguments += '--control' }
                & $Executable @arguments *> "$destination.log"
                $results += [pscustomobject]@{scenario=$label;exit_code=$LASTEXITCODE}
            }
        }
    }
}
$resultName = if ($Resume) { 'process-results-resumed.json' } else { 'process-results.json' }
$results | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $OutputDirectory $resultName)
