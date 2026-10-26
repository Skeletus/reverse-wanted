# M5 stage1 engine-bank decoder: controlled comparison

All **230 shared control fields** are identical across all11 cases/6420 rows; only PCM peak/clipping counters are excluded. This includes physical/filtered/mapped RPM, transmission, all wheels/suspension, Ginsu gains/history and every engine-bank/SKID command. Exact common-field list is retained in comparison.json.

| Scenario | RMS before/after dBFS | Maximum PCM16 difference | Changed channel samples | Clips before/after |
|---|---:|---:|---:|---:|
| automatic_accel_coast_brake | -9.70185 / -9.70021 | 6361 | 939240 | 3514 / 3516 |
| brake_wheel_lock_handbrake | -11.55391 / -11.55071 | 5465 | 478966 | 616 / 616 |
| corner_100_kmh | -13.95013 / -13.95019 | 101 | 239510 | 0 / 0 |
| corner_160_kmh | -14.44995 / -14.44974 | 437 | 239148 | 2 / 2 |
| corner_40_kmh | -12.28820 / -12.28816 | 23 | 239900 | 82 / 82 |
| first_gear_high_rpm | -8.96281 / -8.95965 | 6930 | 555318 | 1314 / 1316 |
| gentle_acceleration | -12.20725 / -12.20702 | 22 | 480000 | 0 / 0 |
| idle | -14.53143 / -14.53116 | 18 | 288000 | 0 / 0 |
| manual_79_128_kmh_shifts | -8.66147 / -8.65817 | 6930 | 749280 | 2396 / 2426 |
| stationary_steering | -14.53143 / -14.53116 | 18 | 288000 | 0 / 0 |
| stop_pause_reset_resume | -10.67944 / -10.67955 | 3693 | 477012 | 1156 / 1158 |

Total pre-saturation clipped channel samples: **9080 → 9116 / 5136000**. Invalid commands and rejected grains remain0.

The correction changes only engine-bank PCM decoding. All source amplitudes are preserved; no normalization, pitch/EQ/gain tuning, asset substitution or physics changes are applied. The matched manual8s plot uses identical spectral scales; its final row shows the measured output difference, not a normalized difference sound. Seven fixed manual windows also retain descriptor comparisons.

A mathematically verified decoder correction can have a small audible effect. These results establish its isolated PCM effect, not a subjective listening improvement or exact retail timbre. Original MP3 states/gain remain unknown; see the separate complete MP3 reference analysis. The model interface does not support audio input, so no subjective listening claim is made.
