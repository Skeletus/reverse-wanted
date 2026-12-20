# Rockport driving regression

**Current and Remastered matched across 2,880 ground-contact ticks and 1,560 desktop driving ticks.** Both tests used the same development build and original installation. The remastered renderer reported 14 BC-compressed surfaces at 2048 px. No streaming errors occurred.

## Ground and contact

Each [road fixture](checkpoints.tsv) ran 120 neutral ticks and 600 low-speed control ticks at 120 Hz. The [paired traces](contacts.csv) show each identical position, speed, grounded wheel count, contact height, material ID, invalid-query count, boundary flag and obstacle flag once. The final two columns preserve both asynchronous readiness signals.

| Starting point | First tick with all four wheels grounded | Grounded on all four wheels | Readiness differences |
|---|---:|---:|---:|
| College, sector 141 | 48 | 672 / 720 | 0 |
| North Junction, upper start | 27 | 693 / 720 | 0 |
| North Junction, lower start | 62 | 658 / 720 | 0 |
| Sector 930 | 60 | 481 / 720 | 32 |

Neither mode recorded invalid wheel queries or boundary blocks. Both reported one obstacle contact at the initial placement in sector 930, on tick 0. All 209 source-layer records matched, including 87 original collision intersections. The physics diagnostic runs before the renderer captures each starting pose.

## Desktop run

The [seven snapshots](desktop.csv) cover initial position, acceleration, braking, steering, handbrake, reverse and reset. Both runs reached 121.797 km/h at three seconds and registered wall contact at the reverse checkpoint. All input and vehicle records matched after removing the streaming-status suffix. That suffix differed on 1,348 desktop ticks and six snapshots. The verifier separately requires no stream error.

[Comparison digests](comparison.csv) use SHA-256 of the matched UTF-8 records joined with LF, excluding headers. These tests sample four diagnostic starts and one scripted route. They do not establish citywide collision parity or measure frame latency.

## Reproduce

From PowerShell 7 in the workspace root with `NFS_MW_ROOT` configured, a local material pack and a fresh output folder, run the following commands. The tested executable's SHA-256 was `EE869DD7C59033F5905746619EFEAC1D747E6060AF823027DE8E7D4960AA3C16`.

```powershell
$out = 'target/remaster-physics-repeat'
New-Item -ItemType Directory -Path $out
$env:ROCKPORT_CAPTURE_HOUR = '15.5'
$env:ROCKPORT_CAPTURE_QUALITY = 'balanced'
foreach ($mode in 'current','remastered') {
    ./target/debug/nfsmw-drive.exe --environment $mode --map-fidelity-checkpoints analysis/remaster/physics/checkpoints.tsv "$out/$mode" 2> "$out/$mode-errors.txt"
    if ($LASTEXITCODE) { throw "Road fixture failed for $mode" }
    ./target/debug/nfsmw-drive.exe --environment $mode --rockport --self-test --no-audio --capture-dir "$out/drive-$mode" 2> "$out/drive-$mode-errors.txt"
    if ($LASTEXITCODE) { throw "Desktop fixture failed for $mode" }
}
./analysis/remaster/physics/verify.ps1 -RawDir $out
```
