# CPU and memory measurements

The machine is recorded in HARDWARE.txt. It uses an AMD Ryzen 5 3500U, eight logical processors and integrated Vega 8 graphics through Vulkan, driver 23.10.24.05.

## Matched ordinary Rockport route

Both runs start at the same default Rockport spawn, use automatic transmission, disable audio, use the same tick-indexed scripted controls and stop after 360 frames. No compilation ran during this comparison. The additional authored-visual residency correction affects the project/editor path and is measured separately.

| Measurement | Legacy | Renderer-corrected |
| --- | ---: | ---: |
| Average frame interval | 32.268 ms | 31.998 ms |
| p95 frame interval | 42.712 ms | 42.809 ms |
| p99 frame interval | 46.512 ms | 46.501 ms |
| Maximum recorded physics tick | 1.118 ms | 2.967 ms |
| Peak working set | 438.0 MiB | 452.0 MiB |
| Resident dynamic bodies, peak | 40 | 23 |
| Resolved prop impacts | 0 | 0 |

These are observations without a speedup claim. Asynchronous streaming admissions differ and fixed-frame runs performed 1,392 versus 1,382 physics ticks. Both begin with equivalent settings and inputs. Their route contains no prop hit, so original-placement impact traces provide the collision comparison. All 360 physics records for the failing sector 474 cone match between the legacy and corrected simulation.

Raw data is in retries-2026-11-10/benchmark-before and benchmark-after. MEASUREMENTS.json includes distributions, commands, process statuses and high-water counts.

## Live streaming endurance

The renderer-corrected standalone completed 10,800 frames, 45,066 fixed ticks, 375.55 simulated seconds and approximately 2.62 km of sampled travel. The repeated control sequence covered a roughly 299 by 135 m region. Original-sector churn is tested separately.

| Measurement | Result |
| --- | ---: |
| Average / p95 / p99 frame interval | 34.796 / 52.875 / 66.189 ms |
| Maximum physics tick | 16.234 ms |
| Mean / p95 physics tick | 0.198 / 0.381 ms |
| Peak working set | 765.3 MiB |
| Peak private bytes | 1,125.8 MiB |
| Average CPU consumption | 0.893 logical cores, approximately 11.2% of this host |
| Resident / awake dynamic bodies, peak | 76 / 1 |
| Candidates / narrowphase hits / vehicle-prop impacts per tick, peak | 1 / 1 / 1 |
| Prop/world contact samples per tick, peak | 32 |
| Fragments / particles | 0 / 0 |
| Known mesh vertex/index/model buffers, peak | 40.0 MiB |
| Streamed GPU payload, peak | 361.2 MiB |
| Pending reserved payload, peak | 51.4 MiB |
| Dropped profiler records | 0 |
| Process exit | 0x00000000 |

The first minute overlapped a fixture build. The raw trace retains those stalls. This route had one late prop impact and no destruction, so dense and destructive acceptance uses the dedicated scenarios. The authored-visual residency correction and Testing Grounds floor correction are validated in their own paths.

During the last active minute, private bytes ranged from 1,098.7 to 1,125.8 MiB and increased by 26.1 MiB. Working set remained below its earlier peak. The run does not establish a long-term private-memory plateau or attribute that growth to allocations, streaming or the driver.

## Editor CPU stall

The old four-prop editor was stopped after more than six minutes. Its trace records 409 complete sector decodes and 161.74 seconds inside sector loading. The first corrected editor completed its entire 432-frame lifecycle test in about 38 seconds with 24 decodes across actual admissions and revisions. This removes repeated source IO from resident frames while retaining the payload budget. These runs include cold preparation and lifecycle operations, so their elapsed times are separate from frame-time percentiles.

## Interpretation

Frame percentiles use nearest rank and include startup/stalls. CPU frame work includes surface wait and submission. Working set and private bytes are separate process measures. GPU counters report known buffers and payload estimates, excluding driver allocation overhead, HUD, render targets and GPU timestamps. Allocation attribution was not measured.

Early floor-free Testing Grounds results are superseded for physics acceptance. Accepted post-floor counts and timings are retained in accepted-2026-11-10/MEASUREMENTS.json.

## Final authored-scene standalone

The final executable runs the saved four-archetype Testing Grounds project through its normal standalone entry point with scripted controls and audio enabled. It completes 600 rendered frames, 2,229 fixed ticks and approximately 217 m of sampled driving. Frame intervals average 30.967 ms, with p95 33.098 ms and p99 34.147 ms. Maximum Drive tick is 0.962 ms. Peak working set is 382.8 MiB.

The route records up to five vehicle/prop impacts, 20 prop/world contact samples, two fragments, 76 particles and three cached water-effect texture keys. All profiler records are retained. This covers actual rendered impacts and floor contacts through ProjectDriver and its resident visual owner.
