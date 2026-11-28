# M6.3 performance and environmental audio

## Desktop comparison

Both development builds ran 3,600 stationary Rockport frames with the full prop system, original assets, a 48 kHz stereo device and the AMD Radeon Vega 8 Vulkan adapter. Measurements use the final 300 frames of each run. Both windows had exactly 40,551,692 mesh-buffer bytes and 376,026,016 bytes of streamed payload, zero pending upload reservations and zero dropped profiler records.

| Measured quantity | Before | After |
|---|---:|---:|
| Frame interval p50 / p95 / p99 | 76.69 / 111.19 / 142.94 ms | 32.19 / 40.32 / 44.24 ms |
| Fixed physics tick p50 / p95 / p99 | 0.383 / 0.676 / 0.970 ms | 0.242 / 0.408 / 0.552 ms |
| Scene-update CPU wall span p50 | 19.64 ms | 0.59 ms |
| Draw-encoding CPU wall span p50 | 36.62 ms | 22.57 ms |
| Estimated process CPU time per frame | 75.75 ms | 33.54 ms |
| Process CPU, average logical cores busy | 0.95 | 1.03 |
| Working set, median | 777.1 MiB | 513.7 MiB |
| Windows per-process 3D GPU utilization, mean | 14.2% | 17.4% |

The GPU utilization readings cover 25 baseline and eight updated samples. They measure engine occupancy, not per-frame GPU execution time. CPU time per frame is estimated from the process CPU-time delta per elapsed second multiplied by the mean frame interval. Both runs had profiling enabled and background build activity. Rendering remains the largest measured cost. The updated median is approximately 31 frames/s for this view. [Detailed measurements](spatial-audio/desktop-comparison.json)

To repeat the comparison on Windows, run `tools/m63_profile_driving.ps1` for each saved binary with a new output directory and `-Frames 3600`, then run `python tools/m63_summarize_driving.py <before-directory> <after-directory>`. Verify the resident resource states match before comparing times.

## Runtime changes

The standalone, editor and capture paths upload untouched props at their baked identity transform. Subsequent frames publish transforms for impacted or hidden sources and live fragments. Reset restores the default matrices and visibility once, and upload completion reapplies live state. Particles validate borrowed geometry. Stream preparation moves independent prop meshes into their prepared sector without duplicating their vertex and index arrays.

The renderer still culls, sorts transparent geometry, and reports submitted instances every frame. It reuses a GPU command bundle only for an exactly matching sequence of buffer identities and index counts. Moving geometry, replaced buffers, changing visibility and transparent ordering remain authoritative. The standalone now returns submitted fragment visibility to the lifetime controller, as the editor already did.

The fixed-step solver computes the vehicle sweep bounds once and retains previous prop poses for actual hits. Single-cell wheel probes borrow the grid's sorted triangle indices. Dormant props remain eligible for swept contact. The renderer, spatial index and audio optimizations introduce no distance-based physics cutoff, collision decimation or reduced map load radius.

## Sound

In standard free roam 93 of the 97 resolved prop-related impact records use the camera-relative smackable route. It stays at its near-field level through 10 m, then attenuates to silence at 60 m in front and 25 m at either side or behind. The original mixer interpolates between directions. Ordinary crashes use car distance with camera azimuth. The runtime reads the installed PC tables and mix map. Impact tails retain initial pan and world contact while their gain follows listener movement. New contacts use the new impact position. Scripted marker emitters follow their moving or rotating source, including detached fragments.

Only occupied layers run on the environmental audio callback. Slots share immutable bank data. Silent layers advance playback position, so returning within range preserves phase. Ten collision states, pair suppression and 25 prioritized playback layers bound concurrent sound. The BMW engine, turbo, tire, and master controls continue through their existing paths. The inspected prop impact path has no positional Doppler input or established geometry occlusion. Other mix maps, surround, wet reverb, dynamic master contributions and matched original-device recordings remain outside the verified result. [Native functions, data and routing](spatial-audio/README.md)

## Isolated measurements

| Release fixture | Before p50 | After p50 | Before p95 | After p95 |
|---|---:|---:|---:|---:|
| 100 dormant props, one physics tick | 20.8 µs | 13.7 µs | 41.2 µs | 22.6 µs |
| 1,000 dormant props, one physics tick | 195.0 µs | 130.6 µs | 372.3 µs | 194.6 µs |
| 64 wheel-support queries | 406.9 µs | 157.4 µs | 690.2 µs | 212.0 µs |

Physics figures are medians of three alternating release trials. The original-bank environmental mixer took 3.90–4.18 ms before and 0.80–0.83 ms after to produce 48,000 idle stereo frames in an ABBA run. Its working set dropped by 48.38 MiB. [Mixer benchmark](spatial-audio/mixer-benchmark.json)

## Installed-asset regression runs

| Headless scenario | Fixed ticks | Tick p50 / p95 / p99 (ms) | Peak working set |
|---|---:|---:|---:|
| Tunnel traversal | 240 | 0.127 / 0.236 / 0.290 | 207.8 MiB |
| 120 target impacts at 250 km/h across four sectors | 43,200 | 0.368 / 2.153 / 4.162 | 766.3 MiB |
| 42 dense/repeated Testing Grounds runs, 14 session lifecycles | 40,320 | 0.369 / 2.277 / 3.279 | 336.8 MiB |
| 20 streamed sector transitions, five loops | 4,800 | 0.379 / 0.744 / 1.351 | 468.8 MiB |

All four scenarios exited successfully with zero invalid-body rejections. The single-sector impact fixtures reported residency guards on 6,960 ticks. The other fixtures reported none. An installed all-map census restored and evicted all 9,687 playable registrations spanning 187 models and 172 attribute/collision pairs. Audio regressions exercised all 2,541 supported variants, directional and distance boundaries, moving attachments, virtualization phase, duplicate suppression, saturated priorities and reset. State retirement uses completion of the final admitted layer and event admission runs at device-buffer boundaries.

## Final build and desktop validation

- The workspace desktop binaries built successfully. All workspace targets, including examples, passed Cargo checking. The default library and integration run passed 374 tests with 107 ignored. Separate installed-resource runs passed all 70 audio tests and the full placement census. Workspace formatting passed.
- A 10,800-frame scripted driving run completed 33,195 fixed ticks, recorded 42 prop impacts and made 33 distinct GPU sector IDs ready. Frame interval p50/p95/p99 was 22.22/45.69/54.49 ms. Peak working set was 634.25 MiB. The profiler dropped zero records. WASAPI reported zero errors and zero deadline overruns. The combined output exceeded full scale on 260,905 channel samples during stress. This counter does not distinguish the BMW and environmental stems.
- Sector 171 PNG captures at ticks 119, 359 and 1,439 were byte-identical to the pre-change files. Final vehicle displacement and boundary-guard count matched. The Testing Grounds editor smoke test passed cancel preparation, play, pause, 100 exact single steps, resume and stop, and verified the document remained unchanged.

The frame-time comparison is specific to the recorded stationary view and hardware. The moving endurance run is a separate workload. A live, level-matched recording of the 2005 executable would still be needed to judge output-device and full-mix parity by ear.
