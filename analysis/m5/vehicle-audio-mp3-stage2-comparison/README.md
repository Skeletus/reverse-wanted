# M5 stage2 startup-only validation and final audio state

All11 cases pass: only effective engine_bank_voice*_gain and PCM peak/clipping differ from stage1. All other shared fields are exactly identical. Stage2 clips:9116→9114. Exact per-field counts are in validation.json.

Final manual CSV contains249 columns. The timeline plots physical crank RPM, original player-shaped audio control RPM, native shift-selected RPM, profile-mapped playback units, actual gear, audio shift state, gain and throttle. It does not label MP3 events or modify simulation.

Original MP4 manual upshifts are visually bounded to(32.3,32.4] and(33.9,34.0]. The Rust timeline uses actual simulated timestamps, with different roads/inputs; these are not synchronized original key or clutch times. MP3 has no gear/RPM telemetry. No time warp, amplitude normalization or subjective parity score is used.
