# M13 standalone performance investigation

## Current road and terrain streaming

The old forecast sampled isolated points along the drive. It could skip a
narrow region and switch the visible terrain all at once. The
[forecast](../../crates/rockport-world/src/streaming/forecast.rs) now checks
visibility polygon crossings along horizontal velocity, camera direction and
the upcoming route. Imminent road crossings and current contact take priority.
Adjacent terrain takes precedence over distant predicted roads. The renderer
can show approaching terrain without exposing the panoramas of another
region. Departing terrain stays visible for up to 90 m. The residency margin
is 140 m and the 42-sector and 384 MiB source limits still apply.

Decode and preparation can overlap. Obsolete work is discarded when the
route changes and collision still waits for GPU acknowledgement.
[Texture refinement](../../crates/nfsmw-render/src/mip_upload.rs) favors
roads and terrain along the next 1.5 seconds of travel, capped at 150 m.
The first view starts at the 256-pixel mip tail for large textures. Transfers
are split into row batches of at most 1 MiB. Each complete level fades in over
120 ms while partial rows stay inaccessible. The 2 ms upload target is soft.
[Terrain LOD](../../crates/nfsmw-render/src/stream_lod.rs) morphs positions
from 72 to 110 m, then blends triangle coverage from 110 to 132 m. Full
retains the 1,500 m far plane.

Two persistent sky-colored gaps in the Highlands were visible even after
uploads had completed. Rays through both gaps hit resident `Gravel 2 Rock`
triangles in scene 650. The alpha test discarded most of
`TRNS_GRAVELA_LE_GRAVELA`. The bright seams at the foot of both tunnel
walls were a second instance of this problem. In scene 709 the only
surface at both gaps was `ARC_TUNNEL_HIGHLANDS_JG`, with alpha 34/255 at
both sampled locations. The [sector loader](../../crates/rockport-assets/src/sector.rs)
preserves RGB and treats the six identified structural ground masks and
the tunnel lining as opaque on terrain. Foliage, fences and water edges
keep their cutouts.

The [weather cover grid](WEATHER.md) also caused periodic CPU spikes at
sector changes. Native exclusion polygons now produce spans once per grid
row, using the same edge rule as point queries. When the grid moves, the
renderer keeps the overlap and rasterizes triangles into the newly exposed
strips. A local change to roof geometry or a jump beyond the field forces a
full rebuild. Remote sector publication no longer invalidates local cover.

### Rainy road and tunnel replays

The baseline and release used the same scripted inputs on an RTX 5060
Laptop GPU at 1280 × 720, Vulkan, Balanced, 2K environment, VSync off,
rain and wetness both 1. The table uses `drive.csv` wall time through
frame submission, excluding the first 60 frames of each drive. The GPU
column is a separate mean for repeated draws at the captured viewpoint.

| Route and build | Frames | Median ms | p95 ms | p99 ms | Maximum ms | Over 25 ms | GPU ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Road before | 540 | 12.12 | 18.79 | 23.93 | 30.52 | 4 | 3.00 |
| Road revised | 540 | 10.94 | 15.38 | 17.93 | 21.96 | 0 | 2.94 |
| Tunnel before | 720 | 13.45 | 24.10 | 30.74 | 36.29 | 32 | 1.92 |
| Tunnel revised | 720 | 12.23 | 17.29 | 20.55 | 27.39 | 2 | 1.89 |

The recorded positions, speed, inputs, collisions, roof checks and weather
exposure matched on all 1,380 frames. Neither drive hit a streaming barrier.
The Highlands captures admitted 1,751 and 1,753 scenery meshes respectively
with zero upload sectors pending. The revised images fill the hillside gaps
and tunnel seams and keep the sidewalk grain visible under full rainfall.

These are individual runs. Background load and GPU clocks can change the
timings. Two tunnel frames still exceeded 25 ms. The fourth frame of
each revised replay stalled during startup, reaching 310 ms on the road
and 230 ms in the tunnel, up from 228 and 211 ms. The traces show long
surface acquisition waits and no recorded sector upload on either frame.
These tests do not cover every approach, machine or weather state.

### High-speed streaming check

The release `player_stream` example follows 4,692 m of native lanes at
320 km/h. All 3,168 samples had an active sector. All mapped road owners
were ready at the car and at the available one- and two-second future
positions. It loaded 129 sectors, evicted 105 and reported zero failed loads.
Peak resident source data was 402,613,040 bytes. The streaming tick took
2.11 ms at p99 and 8.30 ms at worst. Other work was pending in 724 samples.
This checks CPU loading with immediate GPU acknowledgement. The gameplay
replays exercise real uploads.

To repeat with `NFS_MW_ROOT` set to the installed game, use fresh capture
directories and a release build.

```powershell
cargo run --release --offline --locked -p rockport-world --example player_stream -- "$env:NFS_MW_ROOT"
$env:ROCKPORT_GRAPHICS_BENCH = '1'
$env:ROCKPORT_CAPTURE_RAIN = '1'
$env:ROCKPORT_CAPTURE_WETNESS = '1'
cargo run --release --offline --locked -p rockport-runtime --example weather_replay -- target/road-check road bench
cargo run --release --offline --locked -p rockport-runtime --example weather_replay -- target/tunnel-check tunnel bench
```

## Earlier standalone investigation

The standalone host initialized its projection from a one-metre dummy scene.
The default far plane was 100 metres and remained there after entering the
world. The editor and project runner use 1,500 metres. Both the projection and
frustum rejected scenery beyond the shorter range even with Full selected.
The standalone host now uses the editor's 0.05–1,500 m clip range. This is a
visibility ceiling, not a guarantee of 1,500 m of loaded scenery.

The Windows frame limiter was missing short wake-up deadlines. The focused
host now sleeps for the remaining short interval and retains the deadline
through small overshoots. Physics keeps its existing fixed step.

The sector worker can prepare one following sector during upload. Collision
is still published only after visual acknowledgement. The planner follows
velocity, camera direction, race samples and available navigation dots.
Recently wanted packages survive 140 m of travel unless admission needs the
space. The camera can use the next region's scene list. Contact and current
road ownership remain higher priority than speculative work.

The upload pump allows up to 48 small meshes per call within a soft 2 ms
deadline. Individual allocations are not preemptible. Large streamed mip
chains expose the tail starting at 256 pixels on the longest side. At most
one additional 1 MiB row batch is scheduled per pump when time remains.
Complete levels become available through a new view. Incomplete chains stay
sector-local and drop on eviction. GPU storage for the whole chain is reserved
up front. This controls upload traffic, not sparse VRAM allocation.

Balanced, High and Ultra change the streaming horizon (3/4/5 seconds),
small detail distance (95/145/200 m), shadows, lights, vegetation, wet
reflections and scenery range. The fog control uses the existing atmosphere
and regional weather shaders. The default configuration retains Full scenery.

### Recorded runs

Windows, RTX 5060 Laptop GPU, Vulkan, 1280 × 720 standalone. The optimized
test executable enables debug assertions in the host crate to include the
isolated tour. No tour hooks are enabled in the normal release build.

| Camera objective, offscreen | Original | Revised |
| --- | ---: | ---: |
| Unique published world sectors | 42 | 45 |
| Repeat publications | 0 | 0 |
| Mean GPU queue to ready | 29.55 ms | 9.33 ms |
| Worst GPU queue to ready | 215.01 ms | 65.88 ms |
| Mean worker start to ready | 61.70 ms | 42.21 ms |
| Worst worker start to ready | 346.22 ms | 189.06 ms |
| Mean worker load | 31.29 ms | 30.47 ms |
| Worst upload pump | 3.51 ms | 3.46 ms |

Both captures reached 116 km/h at tick 3,000 and finished at 146 km/h.
The original has open sky directly beyond the striped barriers. The revised
capture shows distant terrain, tree lines and buildings. The offscreen
fixture pauses simulation when streaming is incomplete and bypasses VSync.
Its wall time cannot be used as a presentation benchmark.

| Windowed camera objective, 60 cap and VSync | Intermediate | Revised |
| --- | ---: | ---: |
| Drive frame intervals | 1,974 | 3,535 |
| Average FPS | 32.99 | 60.00 |
| Slowest 1% / 0.1% FPS | 21.00 / 20.65 | 55.62 / 54.30 |
| Worst interval | 48.48 ms | 18.53 ms |
| Intervals above 25 ms | 1,754 | 0 |
| Mean host frame / world GPU | 8.61 / 3.23 ms | 7.12 / 2.23 ms |
| Peak working set | 1,034 MiB | 1,115 MiB |
| Peak device-wide NVIDIA memory | 1,481 MiB | 1,577 MiB |

The intermediate build already included predictive loading and mip uploads.
It retained the short clip plane and old Windows wait strategy. It timed out
after the driver stopped. A concurrent build also affected that run. The
revised driver passed the camera at 131 km/h. These are two observations
of the same objective, not a controlled estimate of the effect of each change.
The lows use 1,000 divided by the mean of the slowest rounded-up fraction
of intervals in milliseconds. Host spans include presentation calls.
GPU timestamps bracket the world draw, excluding the host UI and presentation.
Intervals measure starts of host frames, not display scanout. Memory samples
are approximate. Device totals include other applications.

## Verification

The release suites passed 189 renderer, 19 world and 10 standalone tests.
Separate installed-data runs passed three streaming, seven police and two
racing tests. The final editor weather smoke passed 100 exact neutral steps,
pause, resume and stop with the document unchanged. Its 1340 × 930 viewport
recorded a mean 2.83 ms world GPU time and 16.78 ms queue-to-ready time.
The earlier 1340 × 960 smoke recorded 48.44 ms queue-to-ready. Mean editor
frame spans including activation went from 8.42 to 9.42 ms. Different viewport
sizes, weather and sector sets prevent a direct performance conclusion.

The normal production executable initialized the renderer using an isolated
profile. Computer Use could not operate that window, so gameplay timings
above come from the optimized standalone tour build. The final offline
release rebuild matched the launched executable's SHA-256 digest
`937EA5A84BD782935985C7E81947B7B5EAAEB3C6D06E887398160AAF79332ACF`.

### Reproduction and limits

Set NFS_MW_PROFILE_DIR to a fresh trace directory. The game and editor write
runtime CSVs there. The world GPU timer resolves groups of 32 draws and maps
the preceding buffer asynchronously. Incomplete final groups are omitted.
For the development tour build use
`cargo rustc --release --locked --offline -p rockport-game -- -C debug-assertions=yes`.
Set ROCKPORT_QA_TOUR to a **new** directory and ROCKPORT_QA_CAMERA to 1.
Add ROCKPORT_QA_PRESENT=1 for the windowed real-time test. Omit both camera
variables for the broader scripted menu, race, free roam and pursuit tour.
Rebuild with `cargo build --release --locked --offline -p rockport-game`
before distributing the production executable.

The editor smoke scenario uses a different viewport and neutral simulation
steps. It cannot support a matched gameplay speed comparison. The supplied
sprint at gate 3, all districts above 300 km/h, sustained night and weather
changes, and long-session resource pressure still require acceptance runs.
These earlier runs predate mip crossfades. They did not validate a whole-city
HLOD generator or a new occlusion system. The short runs cannot establish
zero pop-in or a 60 FPS floor.
