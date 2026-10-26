# CAR66 auxiliary-bank integration: controlled Rust comparison

Same deterministic Rust scenarios. Whole mix amplitude unchanged; no gain normalization. Original recording is not a matched run.

Physical telemetry identical in all scenarios: **True**. Compared 75 physical fields per row, including all wheels, drivetrain state, position, body angular velocity and boundary/collision guards.

All 159 shared state/control fields identical in all scenarios: **True**. This also covers existing Ginsu RPM/gain controls, complete original SKID packet, tire voice commands and invalid/rejected-command counters. Only PCM peak and clipped-sample counters are excluded because the audible mix changes. Full field list and any mismatches are in comparison.json.

| Scenario | RMS before/after dBFS | Change dB | Pre-saturation clipped channel samples before/after |
|---|---:|---:|---:|
| automatic_accel_coast_brake | -12.20 / -9.56 | +2.64 | 18 / 2540 |
| brake_wheel_lock_handbrake | -14.48 / -11.62 | +2.86 | 0 / 274 |
| corner_100_kmh | -14.16 / -13.91 | +0.24 | 0 / 0 |
| corner_160_kmh | -15.56 / -15.14 | +0.43 | 0 / 0 |
| corner_40_kmh | -16.24 / -11.43 | +4.81 | 0 / 76 |
| first_gear_high_rpm | -13.40 / -8.96 | +4.44 | 12 / 1330 |
| gentle_acceleration | -16.57 / -12.24 | +4.32 | 0 / 0 |
| idle | -29.61 / -14.53 | +15.08 | 0 / 0 |
| manual_79_128_kmh_shifts | -12.21 / -8.17 | +4.04 | 12 / 2674 |
| stationary_steering | -29.61 / -14.53 | +15.08 | 0 / 0 |
| stop_pause_reset_resume | -12.40 / -10.51 | +1.89 | 28 / 1210 |

The plot uses the same FFT4096/Hann/hop1024 PSD settings and fixed -90..-35 dBFS/Hz scale in both columns. No amplitude normalization, time warping, synthetic engine layer, or guessed gain correction is used. A PCM difference is a whole-output difference after saturation; it cannot be called an isolated original bank stem.

Compare the new mix with the retained original manual Q/E 26–36s excerpt separately. The original recording has no matched road, input timing, RPM telemetry or capture gain, so these before/after results establish the integration's effect and preserved simulation, not exact BMW timbre, loudness or pitch parity.
