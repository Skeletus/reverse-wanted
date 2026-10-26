# SELFTEST (identical input files): BMW audio RPM transformation: controlled Rust comparison

Same deterministic Rust scenarios. Source amplitudes unchanged; no gain normalization. Original recording is not a matched run.

Physical telemetry identical in all scenarios: **True**. Compared 75 physical fields per row, including all wheels, drivetrain state, position, body angular velocity and boundary/collision guards.

All 151 required invariant fields are **identical**: the75 physical fields, filtered RPM, and every shared SKID packet/input/player field. Existing Ginsu mapped RPM/envelopes and engine-bank controls are expected to change; comparison.json reports each changed field, row count and numeric range. Audio is separated from physical state.

| Scenario | RMS before/after dBFS | Change dB | Pre-saturation clipped channel samples before/after |
|---|---:|---:|---:|
| automatic_accel_coast_brake | -9.56 / -9.56 | +0.00 | 2540 / 2540 |
| brake_wheel_lock_handbrake | -11.62 / -11.62 | +0.00 | 274 / 274 |
| corner_100_kmh | -13.91 / -13.91 | +0.00 | 0 / 0 |
| corner_160_kmh | -15.14 / -15.14 | +0.00 | 0 / 0 |
| corner_40_kmh | -11.43 / -11.43 | +0.00 | 76 / 76 |
| first_gear_high_rpm | -8.96 / -8.96 | +0.00 | 1330 / 1330 |
| gentle_acceleration | -12.24 / -12.24 | +0.00 | 0 / 0 |
| idle | -14.53 / -14.53 | +0.00 | 0 / 0 |
| manual_79_128_kmh_shifts | -8.17 / -8.17 | +0.00 | 2674 / 2674 |
| stationary_steering | -14.53 / -14.53 | +0.00 | 0 / 0 |
| stop_pause_reset_resume | -10.51 / -10.51 | +0.00 | 1210 / 1210 |

The plot uses the same FFT4096/Hann/hop1024 PSD settings and fixed -90..-35 dBFS/Hz scale in both columns. No amplitude normalization, time warping, synthetic engine layer, or guessed gain correction is used. A PCM difference is a whole-output difference after saturation; it cannot be called an isolated original bank stem.

Compare the new mix with the retained original manual Q/E 26–36s excerpt separately. The original recording has no matched road, input timing, RPM telemetry or capture gain, so these before/after results establish the integration's effect and preserved simulation, not exact BMW timbre, loudness or pitch parity.
