param(
    [Parameter(Mandatory=$true)][string]$OutputDirectory,
    [string]$GameRoot = 'D:\NFS MW\Need for Speed Most Wanted 2005',
    [string]$TargetDirectory = 'target/m63-validation',
    [int]$EnduranceFrames = 10800
)
$ErrorActionPreference = 'Stop'
$output = [IO.Path]::GetFullPath($OutputDirectory)
$original = (Resolve-Path -LiteralPath $GameRoot).Path.TrimEnd('\')
if ($output -eq $original -or $output.StartsWith($original + '\', [StringComparison]::OrdinalIgnoreCase)) {
    throw 'Validation output must be outside the original installation.'
}
if (Test-Path -LiteralPath $output) { throw 'Validation output must be new.' }
New-Item -ItemType Directory -Path $output | Out-Null
$env:NFS_MW_ROOT = $original
& cargo build --offline -j 3 --workspace --bins --examples --target-dir $TargetDirectory *> (Join-Path $output 'bin-build.log')
$buildExit = $LASTEXITCODE
Add-Content (Join-Path $output 'bin-build.log') "exit=$buildExit"
if ($buildExit -ne 0) { throw 'Fresh desktop binary build failed.' }
$failures = [Collections.Generic.List[string]]::new()
$binary = Join-Path $TargetDirectory 'debug'
function Run-Case([string]$name, [string]$executable, [string[]]$arguments) {
    & python tools/m63_watch_process.py (Join-Path $output $name) $executable @arguments
    if ($LASTEXITCODE -ne 0) { $failures.Add($name) }
}
Run-Case 'mixed-effects' "$binary/examples/m63_barrel_capture.exe" @((Join-Path $output 'mixed-effects-captures'), '--mixed-particles')
foreach ($case in @(@(171, ''), @(744, ''), @(474, '212886320'), @(841, '275751744'))) {
    $sector = $case[0]
    $arguments = @((Join-Path $output "cone-$sector-captures"), "$sector", '250')
    if ($case[1]) { $arguments += @('--registration', $case[1]) }
    Run-Case "cone-$sector" "$binary/examples/m63_props_capture.exe" $arguments
}
foreach ($mode in @('original', 'grounds', 'streaming', 'tunnel')) {
    Run-Case "stress-$mode" "$binary/examples/m63_crash_stress.exe" @((Join-Path $output $mode), $mode)
}
foreach ($sector in @(757, 771)) {
    Run-Case "destruction-$sector" "$binary/examples/m63_destruction_scenarios.exe" @((Join-Path $output "destruction-$sector-captures"), "$sector", '250', '0', '1', '--capture')
}
Run-Case 'editor-rockport' "$binary/rockport-editor.exe" @('--smoke-test', (Join-Path $output 'editor-rockport-captures'))
$project = Join-Path $output 'grounds/simultaneous-scene'
if (Test-Path -LiteralPath $project) {
    Run-Case 'editor-grounds' "$binary/rockport-editor.exe" @('--project', $project, '--smoke-test', (Join-Path $output 'editor-grounds-captures'))
} else { $failures.Add('editor-grounds-project-missing') }
$env:NFS_MW_PROFILE_FRAMES = '360'
$env:NFS_MW_PROFILE_INPUT = 'scripted'
Run-Case 'standalone-before' 'target/m63-standalone-legacy.exe' @('--rockport')
Run-Case 'standalone-after' "$binary/nfsmw-drive.exe" @('--rockport')
$env:NFS_MW_PROFILE_FRAMES = "$EnduranceFrames"
$env:NFS_MW_PROFILE_INPUT = 'stress'
Run-Case 'standalone-endurance' "$binary/nfsmw-drive.exe" @('--rockport')
Remove-Item Env:NFS_MW_PROFILE_FRAMES, Env:NFS_MW_PROFILE_INPUT
& python tools/m63_summarize_stability.py $output
@{ failures=@($failures); endurance_frames=$EnduranceFrames; original_root=$original; target=$TargetDirectory } |
    ConvertTo-Json -Depth 4 | Set-Content (Join-Path $output 'RUN-RESULTS.json')
if ($failures.Count) { throw "Validation failures: $($failures -join ', ')" }
