# Complete BMW / synthetic flat-road and wall results

Initial speed is declared; post-contact speed is total speed immediately after the first contact tick. Heading is unwrapped across the retained native quaternion trace, including the fixed visual pi-Y basis. Exact angular impulse sums solve-time r × deltaJ, not post-tick lever arms. Results are measurements, not original-game tolerances.

| Case | Initial km/h | Before/after first-contact speed m/s | After wall-normal speed m/s | Before/after peak yaw rad/s | Before/after final heading degrees | After normal impulse Ns | After net yaw impulse Nms | After max penetration mm | After final speed m/s |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| centered30 | 30.000 | 1.40902 / 0.570735 | 0.193244 | 0.571862 / 0.165872 | -4.68726 / -0.169937 | 10846 | -669.258 | 0 | 0 |
| centered90 | 90.000 | 4.18452 / 1.05723 | 0.345461 | 1.71752 / 0.248357 | -61.7004 / -0.261162 | 32793.5 | -602.13 | 0 | 0 |
| centered180 | 180.000 | 8.36905 / 2.55 | 0.361258 | 3.43508 / 0.189177 | -183.643 / -0.13625 | 65957.7 | -629.315 | 0 | 0 |
| centered220 | 220.000 | 10.2288 / 3.10545 | 0.428287 | 4.19844 / 0.214732 | -264.022 / -0.143126 | 80293.4 | -566.548 | 0 | 0 |
| slight_left | 180.000 | 9.29127 / 9.3863 | 2.96915 | 3.82103 / 3.62724 | 116.61 / 41.3523 | 68335.1 | 9258.1 | 0.000506639 | 0 |
| slight_right | 180.000 | 9.43178 / 9.06681 | 2.898 | 3.87176 / 3.47555 | -131.424 / -43.0831 | 68524 | -9175.87 | 2.98023e-05 | 0 |
| strong_left | 180.000 | 9.29129 / 9.84772 | 3.20251 | 3.82103 / 3.83444 | 228.314 / 92.0434 | 66560.7 | 11305.1 | 1.00017 | 0 |
| strong_right | 180.000 | 9.43177 / 9.97926 | 3.29234 | 3.87176 / 3.88516 | -234.25 / -97.1305 | 66336.1 | -11850.4 | 1.0004 | 0 |
| oblique_left | 180.000 | 10.4082 / 10.8368 | 3.89214 | 4.21739 / 4.22888 | 105.912 / 149.486 | 63441.4 | 14101.8 | 1.00064 | 0 |
| oblique_right | 180.000 | 10.4997 / 10.9232 | 3.96635 | 4.26735 / 4.27806 | -108.643 / -146.756 | 63597.1 | -13710.1 | 1.0004 | 0 |
| side_left | 90.000 | 11.8508 / 11.8374 | 10.7326 | 5.45972 / 5.46252 | 2.11075 / 2.17798 | 32391.6 | 472.059 | 1.00148 | 0 |
| side_right | 90.000 | 11.8524 / 11.8398 | 10.7357 | 5.46636 / 5.46905 | -2.13274 / -2.12185 | 32383 | -460.567 | 1.00088 | 0 |
| sector_duplicate | 180.000 | 8.36905 / 2.55 | 0.361258 | 3.43508 / 0.189177 | -183.643 / -0.13625 | 65957.7 | -629.315 | 0 | 0 |
| persistent | 7.200 | 0.487199 / 0.391277 | 0.132472 | 0.125689 / 0.121706 | -0.073953 / -0.0746372 | 35124.1 | -1.62092 | 0 | 0.0459003 |
