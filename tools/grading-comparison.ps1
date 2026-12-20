# From the repository root, after building rockport-runtime's graphics example.
param(
    [string[]]$Scenes = @(),
    [switch]$Benchmark,
    [string]$Executable = 'target/debug/examples/graphics.exe'
)
$ErrorActionPreference = 'Stop'
$views = [ordered]@{
    sign = @{ Site = 'rosewood-sign'; Hour = '16.7'; View = '1779.6 125.18 -953.73 1772.4 125.23 -950.23'; Offset = '83'; Wet = '0.68' }
    trees = @{ Site = '1438.4736 161.327 -2558.4486 3.03870'; Hour = '11.4'; View = '1438.8358 163.35 -2564.0020 1438.4224 163.11 -2559.0191'; Recording = '1' }
    bus = @{ Site = 'bus-shelter'; Hour = '11.5'; View = '1430.15983 158.62 -2498.00389 1429.96547 158.3282 -2493.00767'; Recording = '1' }
    cafe = @{ Site = '804.2968 149.3477 -2449.5502 1.27749'; Hour = '13'; View = '807.58154 151.10514 -2447.73450 803.16545 151.14584 -2450.0793'; Recording = '1' }
    rosewood = @{ Site = '1762.762 147.2841 -2508.818 2.698003'; Hour = '10'; View = '1764.7792 149.46594 -2513.0632 1762.762 149.36 -2508.818'; Recording = '1' }
    day = @{ Site = 'street'; Hour = '15.5' }
    sunset = @{ Site = 'street'; Hour = '17.2'; Wet = '0.65' }
    cloudy = @{ Site = 'street'; Hour = '15.5'; Clouds = '0.95' }
    rain = @{ Site = 'street'; Hour = '15.5'; Rain = '0.86'; Wet = '0.9' }
    night = @{ Site = 'street'; Hour = '23' }
}
if (!$Scenes.Count) { $Scenes = $views.Keys }
$base = 'target/grading'
New-Item -ItemType Directory -Path $base -Force | Out-Null
$previous = @{}
try {
    foreach ($name in $Scenes) {
        if (!$views.Contains($name)) { throw "Unknown scene $name" }
        $view = $views[$name]
        $settings = @{
            ROCKPORT_COMPARE_GRADING = '1'
            ROCKPORT_RECORDING_FOV = $view.Recording
            ROCKPORT_CAPTURE_SITE = $view.Site
            ROCKPORT_CAPTURE_HOUR = $view.Hour
            ROCKPORT_CAPTURE_VIEW = $view.View
            ROCKPORT_CAPTURE_SUN_OFFSET = $view.Offset
            ROCKPORT_CAPTURE_RAIN = if ($view.Rain) { $view.Rain } else { '0' }
            ROCKPORT_CAPTURE_CLOUDS = $view.Clouds
            ROCKPORT_CAPTURE_WETNESS = if ($view.Wet) { $view.Wet } else { '0' }
            ROCKPORT_GRAPHICS_BENCH = if ($Benchmark) { '1' } else { $null }
        }
        foreach ($key in $settings.Keys) {
            if (!$previous.ContainsKey($key)) { $previous[$key] = [Environment]::GetEnvironmentVariable($key) }
            Set-Item -LiteralPath "Env:$key" -Value $settings[$key]
        }
        $dir = "$base/final-$name"
        Write-Output "Capturing $name"
        & $Executable $dir > "$dir.log" 2>&1
        if ($LASTEXITCODE -ne 0) { throw "Capture failed. See $dir.log" }
        $hashes = foreach ($preset in 'modern', 'zero', 'classic', 'half', 'remastered') {
            (Get-FileHash -LiteralPath "$dir/street-$preset.png").Hash
        }
        if ($hashes[0] -ne $hashes[1] -or ($hashes | Select-Object -Unique).Count -ne 4) {
            throw "Expected Modern and 0% to match, with three distinct graded frames at $name"
        }
        if ($Benchmark) {
            Get-ChildItem $dir -Filter 'street-*-gpu.txt' | ForEach-Object {
                Write-Output "$($_.BaseName) $(Get-Content -LiteralPath $_.FullName)"
            }
        }
    }
} finally {
    foreach ($key in $previous.Keys) {
        Set-Item -LiteralPath "Env:$key" -Value $previous[$key]
    }
}
