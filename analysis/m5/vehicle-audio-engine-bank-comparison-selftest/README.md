# SELFTEST (identical input files): CAR66 auxiliary-bank integration: controlled Rust comparison

Same deterministic Rust scenarios. Whole mix amplitude unchanged; no gain normalization. Original recording is not a matched run.

Physical telemetry identical in all scenarios: **True**. Compared 75 physical fields per row, including all wheels, drivetrain state, position, body angular velocity and boundary/collision guards.

| Scenario | RMS before/after dBFS | Change dB | Pre-saturation clipped channel samples before/after |
|---|---:|---:|---:|
| automatic_accel_coast_brake | -12.20 / -12.20 | +0.00 | 18 / 18 |
| brake_wheel_lock_handbrake | -14.48 / -14.48 | +0.00 | 0 / 0 |
| corner_100_kmh | -14.16 / -14.16 | +0.00 | 0 / 0 |
| corner_160_kmh | -15.56 / -15.56 | +0.00 | 0 / 0 |
| corner_40_kmh | -16.24 / -16.24 | +0.00 | 0 / 0 |
| first_gear_high_rpm | -13.40 / -13.40 | +0.00 | 12 / 12 |
| gentle_acceleration | -16.57 / -16.57 | +0.00 | 0 / 0 |
| idle | -29.61 / -29.61 | +0.00 | 0 / 0 |
| manual_79_128_kmh_shifts | -12.21 / -12.21 | +0.00 | 12 / 12 |
| stationary_steering | -29.61 / -29.61 | +0.00 | 0 / 0 |
| stop_pause_reset_resume | -12.40 / -12.40 | +0.00 | 28 / 28 |

The plot uses the same FFT4096/Hann/hop1024 PSD settings and fixed -90..-35 dBFS/Hz scale in both columns. No amplitude normalization, time warping, synthetic engine layer, or guessed gain correction is used. A PCM difference is a whole-output difference after saturation; it cannot be called an isolated original bank stem.

Compare the new mix with the retained original manual Q/E 26–36s excerpt separately. The original recording has no matched road, input timing, RPM telemetry or capture gain, so these before/after results establish the integration's effect and preserved simulation, not exact BMW timbre, loudness or pitch parity.
