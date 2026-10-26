# M5 low-speed measurements (2026-10-14)

The user observed forward movement while the HUD displays 0 km/h. This is distinct from the earlier partial-throttle backward-creep observation. The baseline below uses original BMW attributes and the playable native force path, on a synthetic flat course. It is not an original-game trace.

## Baseline observations

`low-speed-baseline/summary.json` summarizes seven complete baseline scenarios and an incomplete historical-keyboard-brake scenario. The latter reached the synthetic rear course edge at 8.983 seconds; it is not a passing scenario. Later runs shorten that historical-input case to three seconds.

| Direct physics input | Final speed after 20 s | Forward-moving HUD-zero samples | Distance traveled while HUD rounds to zero |
|---|---:|---:|---:|
| Idle in first gear, flat | 0.263259 m/s | 1151 | 0.775098 m |
| Brake from 5 km/h, release on first <0.001 m/s sample | 0.241259 m/s | 1366 | 0.798257 m |
| Full brake held, flat | 0 m/s | 2 transitional samples | 0.002882 m |
| Full brake held, +3% slope | 0 m/s | 2 transitional samples | 0.002129 m |
| Full brake held, -3% slope | 0 m/s | 1 transitional sample | 0.002276 m |

The HUD title formats signed `speed * 3.6` with zero decimal places. A speed below roughly 0.138889 m/s therefore still displays zero. Rounding explains the hidden movement; it does not explain its physical cause.

At idle on the flat course, shaft torque is exactly zero, RPM settles to 800, and wheel longitudinal forces are approximately 0.0001 N. Nevertheless, the world-Z force entering integration is around -15.9 N at the first recorded tick, falling to around -15.4 N after 20 seconds. The accumulated world-Z force before native stop processing is approximately -7.95 N, becoming -15.91 N afterward. Native stop action 2 runs on every recorded idle-flat tick. Thus residual drivetrain torque is not the demonstrated source in this direct-input test. The braking branch (stop action 1) suppresses motion when brake input is present.

The original player-input no-pedal idle-brake routine is a separate upstream dependency. Direct `Vehicle::step(Input::default())` deliberately bypasses this layer. Corrected player-input cases must use the same recovered adapter as the playable driver, and be reported separately from these direct-input cases. The force projection/stop behavior and contact adapter remain traceable in the CSV rather than being hidden with a velocity clamp.

## Reproduction

```powershell
cargo build -p nfsmw-drive --offline
.\target\debug\nfsmw-drive.exe --game-root 'D:\NFS MW\Need for Speed Most Wanted 2005' --low-speed-scenarios analysis/m5/low-speed-current
python tools/summarize_m5_low_speed.py analysis/m5/low-speed-current --output analysis/m5/low-speed-current/summary.json
```

All CSV rows record the just-completed 1/120-second tick. Inputs on a row drove that tick. Integration force/torque fields belong to the preceding force accumulation, while `next_force_*` fields will be consumed by the next tick. Position differences include suspension/COM corrections. Contact points/normals are retained-contact observations; `grounded` identifies whether that retained contact is actively supporting the wheel. Missing contacts are written as NaN. World-Z is opposite the initial forward direction.

Runtime capture telemetry includes unrounded and rounded HUD speed, integration displacement, body integration/stop snapshots, crank state, and all wheel diagnostics. The expanded telemetry is read-only and changes no dynamics. Brake torque diagnostics follow the same original coefficient products as the tire kernel; they represent applied brake-demand magnitudes rather than a separately guessed signed torque law.

Manual original-game comparisons remain necessary, using keyboard and unchanged tuning as confirmed by the user. No original low-speed parity is claimed.

## Original-game manual comparison protocol

Use the stock BMW M3 GTR with keyboard and unchanged handling tuning. At a visibly flat, unobstructed road, record video of the HUD and a stationary road landmark. Brake until the vehicle visibly stops, release both pedals for 20 seconds, then repeat with the brake held. Repeat with no pedal input immediately after reset/spawn. For each case note displayed gear/RPM, the time spent displaying zero, and any visible displacement relative to the landmark. Repeat on a mild uphill and downhill road; report direction rather than inferring an exact road slope from the camera.

These observations can establish whether original no-pedal resting behavior differs. HUD-only video cannot measure exact sub-km/h speed, clutch torque, or wheel angular velocity. Executable-backed internal original measurements are still needed for those quantities and for numerical parity. Keep the earlier partial-throttle backward-creep case separate by recording its nonzero pedal input.

The final runner also records `recovered_keyboard_*` cases through `Vehicle::prepare_player_input`, the same adapter used by the playable driver. It logs raw and prepared pedals separately. These cases settle using the adapter before timing begins; direct-input cases intentionally do not. The keyboard brake-release case starts at 10 km/h and releases at the first HUD-zero sample (<0.5 km/h); the recovered idle-brake path must establish the actual resting state afterward. The direct-input brake-release case separately releases only below 0.001 m/s. Holding keyboard brake is a direction-request test and can select reverse, so it is not equivalent to holding a direct physics brake input.

Course names containing `positive_z_grade` and `negative_z_grade` refer explicitly to `dy/dz = +0.03` and `-0.03`. The initial vehicle faces negative Z, so positive Z grade is downhill along its forward direction. Initial capture logs used `uphill`/`downhill` aliases; the CSV files were renamed to these unambiguous coordinate labels without changing their contents. Numeric `slope_z` in every row is authoritative.

## Integrated player-input measurements

The combined native automatic transmission and shared pedal adapter completed all 20 scenarios without collision/boundary contamination (`low-speed-current.log`, exit 0). These measurements activate recovered player pedal arithmetic with the declared HOST signed-forward-m/s speed input. They do not close original IVehicle cache producer/units/cadence parity.

| Scenario | Final speed | Path while HUD rounds to zero | Native stop behavior |
|---|---:|---:|---|
| Recovered keyboard no pedals, flat, 20 s | 0 m/s | 0 m | action 1 on all 2400 ticks |
| Recovered keyboard no pedals, +3% Z grade, 20 s | 0 m/s | 0 m | action 1 on all 2400 ticks |
| Recovered keyboard no pedals, -3% Z grade, 20 s | 0 m/s | 0 m | action 1 on all 2400 ticks |
| Recovered keyboard brake then release at HUD zero, 20 s | 0 m/s | 0.001505 m during transition | action 1 on 2368 ticks |
| Direct physics no-pedal input, flat, 20 s | 0.263259 m/s | 0.775098 m | action 2 on all 2400 ticks |
| Direct physics brake then release below 0.001 m/s, 20 s | 0.241259 m/s | 0.798257 m | action 2 after release |

This supports the missing original idle-brake input layer as the demonstrated playable resting-behavior discrepancy: enabling that recovered upstream behavior stops flat and mild-slope creep through the already-active native braking/stop branch. No suspension constants, rigid-body integration formula, velocity clamp, or HUD hiding was added. Direct no-brake physics remains a deliberately different boundary condition and retains its residual-force drift.

The installed-asset regression `low_speed::tests::recovered_keyboard_idle_brake_holds_flat_vehicle_after_settling` passed. It checks 20 seconds of prepared no-pedal input, original brake demand, stop action 1, and stationary velocity/displacement after settling. Workspace/Clippy/installed-asset aggregate logs are under `transmission-rest-*`.

The separate partial-throttle backward-creep issue remains: at ten seconds, direct 0.3 throttle gives -0.294783 m/s and prepared keyboard 0.3 throttle gives -0.209908 m/s. The idle-brake branch correctly does not run while throttle is positive. This result must not be described as solved by the resting fix.

At fifteen seconds the full-launch scenarios reach 89.0861 m/s direct and 89.0666 m/s with prepared keyboard inputs. Holding keyboard S selects reverse through the recovered direction request and pedal swap, so its -35.8103 m/s after three seconds is not a direct full-brake holding test. Reverse-to-forward and automatic up/downshift courses completed; transmission-specific recovered routines and transition analysis are documented separately.

Recalculate all metrics with:

```powershell
python tools/summarize_m5_low_speed.py analysis/m5/low-speed-current --output analysis/m5/low-speed-current/summary.json
python tools/summarize_m5_low_speed.py analysis/m5/low-speed-current --reference analysis/m5/low-speed-baseline --output analysis/m5/low-speed-current/comparison.json
```
