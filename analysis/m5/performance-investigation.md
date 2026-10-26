# M5 performance investigation

User-reported freezes were reproduced before changing handling. Suspension,
native tire/body dynamics, textures, triangle content and geographic guards were
held fixed. Opt-in traces cover wall-time phases, worker events and collision
counters. No original-game parity claim follows from these measurements.

## Measured root cause before optimization

Two idle Rosewood GPU runs reproduced frames of 1349.1859 and 1350.2015 ms.
The refined run logged 600 frames with no profiling records
lost. CPU frame p50/p95/p99/max: 44.9944/
54.6685/150.939/1350.2015 ms.
The worst scene-update span was 828.604 ms and contained ten complete sector
uploads (1053,1052,181,848,184,168,849,165,183,161). Individual uploads took
6.3–109.7 ms; CPU batching up to 16.2 ms. The preceding frame physics/streaming
span reached 457.5 ms through repeated resident collision rebuilds/admissions;
vehicle integration itself peaked below 0.4 ms per step in the first run.

This establishes a main-thread admission/resource-creation burst. It does not
attribute every stall to raw disk I/O, GPU execution, or a scheduler wait.
Background disk/decode spans and main surface acquire/submit/present spans are
separate in the raw trace. Hardware GPU timestamps, cache misses, allocator call
counts and OS wait reasons are not measured. Process CPU/memory/page-fault/I/O
and per-thread cumulative CPU are sampled separately without elevated ETW.

## Evidence-preserving change

- Stream admission runs once per render frame rather than inside every catch-up
  physics tick. Fixed physics dt and existing delay cap are unchanged.
- The asset worker prepares each sector's complete collision grid once. Ordered
  Arc-backed sector views replace repeated concatenation/grid rebuilding; tests
  compare contacts, tie ordering, obstacle safety and camera obstruction.
- GPU resource creation is incremental, with a 2 ms soft scheduling budget and
  eight-draw ceiling. One indivisible allocation may exceed the budget. All mesh
  attributes, triangles and texture pixels are retained. Texture deduplication
  survives across chunks; incomplete sectors publish atomically, unload cancels
  partial work, and CPU/GPU pending reservations remain bounded.
- Only GPU-ready sectors enter the playable collision view. Initial uploads
  complete before the simulation clock begins. Headless tests explicitly consume
  CPU-prepared sectors without pretending a GPU upload occurred.

## Reproduce

```powershell
$env:NFS_MW_PROFILE_DIR='analysis/m5/performance-replay'
$env:NFS_MW_PROFILE_FRAMES='600'
$env:NFS_MW_PROFILE_INPUT='idle'
cargo run -p nfsmw-drive --offline -- --rosewood --game-root "D:\NFS MW\Need for Speed Most Wanted 2005"
python tools/summarize_m5_profile.py analysis/m5/performance-replay --out analysis/m5/performance-replay/summary.json
```

Use PROFILE_INPUT=scripted for deterministic accelerator/brake/steer inputs,
without screenshot GPU waits. Frame time remains real wall time. For manual
profiling, omit PROFILE_INPUT/PROFILE_FRAMES and retain PROFILE_DIR. F12 captures
are explicitly labeled and their blocking GPU readback must not be treated as
an unexplained driving freeze. The normal focus pause remains enabled.

`tools/profile_process.py PID --duration 60 --output process.csv` samples process
counters; thread-enumeration overhead and sample age are recorded. Match its UTC
times to runtime CSV epoch metadata. Profiling is opt-in and uses a bounded,
nonblocking queue plus a separate buffered writer; inspect dropped-record count.

## Before/after results

| Run | Frames | p50 ms | p95 ms | p99 ms | Maximum ms |
|---|---:|---:|---:|---:|---:|
| Before, original synchronous admission | 900 | 45.7841 | 63.4184 | 95.2932 | 1349.1859 |
| Admission/upload fix, original graphics build | 1800 | 61.2138 | 85.5930 | 113.0477 | 305.9131 |
| Admission/upload fix and optimized graphics dependencies | 900 | 33.7635 | 63.6793 | 80.6499 | 149.1281 |

Both 900-frame runs reached twenty resident sectors. The intermediate 1800-frame
run is longer and traverses a different amount of simulated time with idle input;
its percentiles are not a strict equal-duration comparison. The coarse idle
replay uses actual wall time, rather than a prerecorded identical trajectory.
The results establish removal of the reproduced one-second admission burst;
they do not promise every frame meets a 16.7 ms budget. The optimized worst frame
still contains CPU scene batching/payload accounting and command encoding.
Original assets, triangles and pixels were not reduced. Native vehicle compilation
retains its prior optimization level; only wgpu/wgpu-core/wgpu-hal were optimized.

Raw traces and percentile summaries are under performance-before-run1,
performance-before-refined, performance-after-backpressure and
performance-optimized. Correlated summary-context.json identifies nearby stream
events and overlapping spans. Queue drop count is zero in the completed runs.
The first performance-after-idle run stopped at the existing memory budget;
that failed result is preserved separately and motivated GPU-completion
backpressure. It is not included as a passing performance result.

WPR is installed but CPU/GPU/DiskIO recording failed with host policy error
0xc5585011 (no ETW session was started). Consequently GPU hardware timelines,
cache-miss counters and precise OS wait reasons remain unmeasured. Surface
acquisition/submission/presentation and explicit screenshot GPU waits are API
wall-time observations. Process counters and per-thread CPU are read-only
samples; thread enumeration itself is relatively expensive and its cost is
retained. Global allocator hooks were not added to the unsafe-free Rust code.

Suspension and tire formulas were held fixed during performance diagnosis. The
later per-gear efficiency and steering changes have separate evidence ledgers.


## Final prepared-scene run

performance-prepared-final: 900 frames, p50 35.9415 ms, p95 54.8003 ms,
p99 68.7677 ms, maximum 108.3814 ms; complete trace, zero dropped records.
The earlier 900-frame baseline maximum was 1349.1859 ms. Final CPU preparation
(validation, batching, payload and texture fingerprint accounting) executes on
the asset worker; initial sector preparation occurs before the simulation clock.
Original unbatched meshes still supply collision classification. Renderer tests
verify attributes, triangles, pixels and payload equivalence. All 20 sectors
loaded; this remains a wall-time scripted-input comparison, not an identical
recorded trajectory or a guarantee against every possible stall.

The normal telemetry-path scripted 600-frame run performance-manual-path also
completed: p50 30.8951, p95 37.644, p99 65.2005, maximum 121.5258 ms.
No screenshot was requested in these performance runs.
