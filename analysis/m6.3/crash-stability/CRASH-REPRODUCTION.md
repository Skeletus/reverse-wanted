# Reproduction and validation commands

Use the repository root as the working directory. Set NFS_MW_ROOT to the installed game directory. All outputs must be fresh and outside that installation.

```powershell
$env:NFS_MW_ROOT='D:\NFS MW\Need for Speed Most Wanted 2005'
$env:CARGO_INCREMENTAL='0'
$env:CARGO_TARGET_DIR='target/m63-validation'
cargo build --offline -j 3 --workspace --bins --examples
```

## Actual tilted cone

```powershell
python tools/m63_watch_process.py target/cone-watch target/m63-validation/debug/examples/m63_props_capture.exe target/cone-capture 474 250 --registration 212886320
```

This loads the exact original source, settles the actual BMW on original ground and launches it through the normal fixed-step driving pipeline. The legacy run receives an impulse at tick zero, moves the cone 77.50 m, then exits during the first impact render. The corrected capture produces all nine frames. Source orientation makes this placement more diagnostic than the initially passing sector 171 cone.

Sector 841 registration 275751744 requires neighboring original ground. The shared fixture now admits those neighbors through Rockport streaming and retains their original scenes. The initial single-sector setup error is preserved.

## Mixed original effects

```powershell
python tools/m63_watch_process.py target/mixed-watch target/m63-validation/debug/examples/m63_barrel_capture.exe target/mixed-capture --mixed-particles
```

The probe uses installed glass and water profiles with fixed seeds at a diagnostic pose. It requires more than three valid texture batches at tick 12 and feeds the live particle renderer. The legacy process exits with a glass-budget error. The corrected run accepts five keys and completes all checkpoints.

## Full matrix

```powershell
./tools/run_m63_crash_stress.ps1 -OutputDirectory analysis/m6.3/crash-stability/validation-NEW
```

The script builds desktop binaries and examples, records individual failures, and continues independent scenarios. It includes original cone/pylon captures, 120 repeated original impacts, dense/mixed/simultaneous Testing Grounds episodes, sector churn, a short original tunnel roll, storefront destruction, editor lifecycle checks and a 10,800-frame standalone run.

The before comparison expects the retained target/m63-standalone-legacy.exe snapshot. Hashes are in resumed/legacy-binaries.json. Historical before/after labels inside the older coupling fixture refer to a previous physics-coupling investigation and are unrelated to the renderer fix.

## Artifact status

ROOT-CAUSE.md identifies the captured application errors. ADJUDICATION.json identifies setup failures, investigator-stopped runs and their successful replacements. Accepted checks and the post-floor matrix are in accepted-2026-11-10. The other directories preserve the investigation, including the floor-free trajectories that exposed missing body collision.
