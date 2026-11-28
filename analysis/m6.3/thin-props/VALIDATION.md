# Thin roadside props

The original registrations and controller details are in [Native behavior](NATIVE-BEHAVIOR.md) and the [per-model inventory](roadside-identities.csv). Rockport placements retain the native solid, collision and attribute keys. In Prop Testing Grounds, select the model in the asset catalog and place it in the impact lane. To exercise a suspended cable, place it within 20 world units of a matching traffic pole and strike the pole.

The effects use the original leaffall1, sprkdir_md1 and sprkdir_lg1 emitter groups (4a707043, 8566e9e3 and b6db8816). Each group resolves its own emitter records, texture keys and lifetimes. The leaves and sparks use the InGameB texture pack. Some fragment meshes also use GRAY_MID_A (8c58916b). Its 128 by 128 texture is in the leading plain TPK of GLOBAL/InGameA.bun, at descriptor key offset 0x1f10. Rockport and the fragment loader now read that same material.

## Installed coverage

The city export grew from 9,687 placements, 187 models and 172 attribute/collision pairs to 12,562 placements, 210 models and 195 pairs. The additions comprise 1,429 lights and poles, 417 trees, 649 shrubs, 336 signal heads and 44 cables. The [registration ledger](registered-physics.csv) gives original geometry, mass, fragment bindings and each affected placement. Nineteen lights, three heads and seven cables have nonrigid initial collision poses beyond the current solver. The original executable uses separate body and primitive matrices for these placements. The [first-contact investigation](../full-prop-coverage/SCALED-PLACEMENTS.md) explains the discrepancy.

The original-asset suites passed 17 asset regressions, 70 audio regressions and the leaf/medium-spark/large-spark texture and lifetime test. The installed destruction fixture verified the signal-head wake threshold, a cable response at 19.99 units and exclusion at 20, removal of the original elevated/upright collider, inherited linear and angular velocity, positive terrain contact over 480 ticks, visual-only tree stump, spatial sound dispatch and reset. Individual general rigid prop-to-prop encounters and matched original-client trajectory/audio recordings remain unverified.

## Desktop measurements

Both runs used the same development build profile, Rockport spawn, stationary BMW, Vulkan Vega 8 hardware, input, instrumentation and 3,600-frame limit. The table covers the last 3,000 frames, including sector streaming. Compilation and other host activity were present during these observations, so small changes cannot be attributed to the patch alone.

| Metric | Previous build | Expanded props |
|---|---:|---:|
| Frame interval p50 / p95 / p99, ms | 27.56 / 56.08 / 63.03 | 27.54 / 45.77 / 63.81 |
| Fixed drive step p50 / p95 / p99, ms | 0.233 / 0.441 / 0.598 | 0.220 / 0.434 / 0.588 |
| Estimated process CPU ms per frame | 29.91 | 29.92 |
| Median working set, MiB | 532.2 | 518.7 |
| Mean 3D GPU utilization | 17.2% | 18.6% |

In the final 300 fully resident frames, frame p95 was 59.74 ms before and 35.18 ms after. The two workloads held 376,026,016 and 376,531,552 bytes of streamed payload respectively. Both recordings had zero dropped trace records. The rebuilt desktop reported zero audio errors, missed audio deadlines and clipped samples in this stationary run.

## Regression runs

The fresh workspace binary build passed. The default library and integration run passed 375 tests with 110 ignored. Installed suites were run separately. The all-city lifecycle test published, reset and evicted all 12,562 placements. The Testing Grounds BMW lane passed all 21 directly contactable models for 840 fixed ticks each, including both signal heads and both Italy streetlights. The separate area-stimulus fixture exercised the suspended cable behavior. The editor smoke test passed preparation cancellation, Play, Pause, 100 exact steps, Resume and Stop and verified that the document bytes were unchanged.

The additional 10,800-frame scripted desktop run completed 22,376 fixed ticks with 26 distinct GPU-ready sectors, zero dropped trace records and no prop impact on this route. Frame interval p50/p95/p99 was 16.78/22.14/30.11 ms and peak working set was 563.2 MiB. The audio backend reported no errors or missed deadlines and 11,552 clipped channel samples in the combined mix. The BMW impact lanes provide the destruction coverage for this measurement.

All workspace targets passed Cargo checking, and the workspace formatting check passed. The fresh headless stress executable completed the following fixtures with zero body rejections.

| Fixture | Fixed ticks | Tick p50 / p95 / p99, ms |
|---|---:|---:|
| 120 targeted Rockport impacts, 250 km/h initial speed, four sectors | 43,200 | 0.253 / 1.256 / 1.697 |
| 42 repeated and dense Testing Grounds scenarios | 40,320 | 0.260 / 1.672 / 2.339 |
| 20 sector transitions over five loops | 4,800 | 0.252 / 0.491 / 0.673 |

The single-sector impact fixture recorded 6,960 ticks with its residency guard, the same count as the preceding performance baseline. The other two fixtures recorded zero. These fixtures exercise regression workloads on the expanded build. The dedicated BMW lane and cable stimulus tests establish the per-model destruction results.
