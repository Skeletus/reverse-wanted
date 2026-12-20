# Rain in Rockport

[Compare six scenes and watch the drives](index.html) · [Benchmark data](benchmarks.csv) · [Frame times](telemetry/frame-times.csv) · [Resource samples](telemetry/resources.csv)

The same scripted controls drive the Rockport Engine vehicle solver at 120 Hz in each build. The camera, lights, streamed sectors, traffic, opponents and HUD update with the simulation. The release executable reads the installed game data. It draws to a hidden window and records at a fixed 30 frames per simulated second. These clips show gameplay with scripted inputs, including vehicle contacts. Their playback rate is independent of rendering speed.

| Scene | Before | After | Recording |
|---|---|---|---|
| Daylight with traffic at 13:00 | [Dry](before/road.png) | [Rain](after/road.png) | [High-speed drive, 10 s](road.mp4) |
| Highlands at 17:30 | [Dry](before/tunnel.png) | [Rain outside](after/tunnel.png) | [Both tunnel portals, 13 s](tunnel.mp4) |
| Sunset at 18:15 | [Dry](before/sprint.png) | [Rain](after/sprint.png) | [Sprint 15.2.1 launch, 11 s](sprint.mp4) |
| Four police units at 22:00 | [Dry](before/pursuit.png) | [Rain](after/pursuit.png) | [Pursuit, 7 s](pursuit.mp4) |
| Parked inspection at 15:30 | [Body](before/detail.png) · [Hood](before/hood.png) | [Body](after/detail.png) · [Hood](after/hood.png) | [Storm arriving and clearing at 16:30, 19 s](transition.mp4) |

**Before** uses the local engine sources copied before the weather changes, with the default dry paving. **After** uses maximum rainfall, wetness and standing water, except where geometry blocks the weather. Each still is a full-resolution renderer PNG. The four drives use Balanced settings and Modern Chase. The two inspection views use High and move the camera relative to a parked car. The clips include the gameplay mixer sampled at 48 kHz stereo, then encoded as AAC.

## What the runs exercised

The [road run](telemetry/road.csv) starts on lane 1430 and follows a route toward 10066. The [Highlands run](telemetry/tunnel.csv) starts on lane 10060 toward 6361 with normal steering and acceleration but no traffic. Both use scenario launch speeds. The [sprint](telemetry/sprint.csv) starts from the event grid with three AI rivals. The [pursuit](telemetry/pursuit.csv) starts on lane 6561 in Pursuit Testing Grounds. The script holds the look-back control from 1.5 to 5.8 seconds. The race and pursuit are opening segments only.

The [transition](telemetry/transition.csv) uses the editor's rain setting with a two-second response and leaves accumulation unlocked. The targets are dry at launch, 19% at one second, 51% at four seconds, 100% at seven seconds and dry at fifteen seconds. It captures the start of drying. The natural forecast operates over a longer interval.

- **Handling** — All 1,230 paired driving frames matched the [control](telemetry/control.csv) in logged position (0.0001 m precision) and speed (0.001 km/h precision). The traffic drive reached 234.8 km/h with up to four active civilian cars, the tunnel run 219.0, the sprint 212.7 and the pursuit 86.8.
- **Cover** — Both camera and vehicle reported zero exposure in all 252 frames from 2.2 to just before 10.6 seconds inside the Highlands bore. Local wetness and tire puddle contact were zero throughout that interval. The camera moved back into rain between the overhead beams at the exit.
- **Water and sound** — Film reached 95.2% in the transition and remained at 92.7% when the clip ended with zero rainfall. All five MP4s decoded with video and sound. No raw 16-bit channel sample reached full scale in the five recordings.
- **Visible limits** — White gaps along some terrain edges and the base of the tunnel walls are also present in the dry controls. A few impacts with scenery and traffic occur during the scripted drives.

## Automatic showers and drying

At the downtown start, the engine ran [two full 503-second forecasts](telemetry/auto.csv) at 14:00 with no rain or wetness override. The car remained parked for 120,720 physics steps. The renderer sampled every 30th step, giving 4,024 frames over 1,006 simulated seconds. This accelerated run tests weather state over time. It is separate from the frame-time benchmarks.

| Cycle | Rain visible, s | Water under tires, s | Film reads dry again, s |
|---|---:|---:|---:|
| 1 | 151.25–259.25 | 194.25–256.00 | 357.25 |
| 2 | 654.25–762.25 | 697.25–759.00 | 860.25 |

Both cycles peaked at 80% rain and 100% surface wetness. The table uses the first and last nonzero samples at three decimal places and the first dry sample afterwards. The [106 resource samples](telemetry/auto-resources.csv) peaked at 1,258 MiB of process RAM and 1,345 MiB of adapter VRAM. Both finished below their initial readings. This short stationary test cannot rule out leaks during extended streaming.

## Standalone career

The [standalone tour](career/tour.txt) used an isolated profile with rain at 88% and storage at 95%. It started a [career sprint](career/race.png), paused, visited the [garage](career/garage.png), resumed the race, then used the existing progression fixture to test [free roam](career/waypoint.png) and a [pursuit objective](career/pursuit.png). World precipitation stayed out of the showroom. This debug run is separate from the performance measurements.

## Editor

The [Weather panel](editor.png) shows full rain and a locked wetness of 90%. The [editor smoke test](editor-smoke.txt) set those values during a paused session, verified them in the renderer, switched to instant dry and unlocked the film. It checked that precipitation stopped, completed 100 physics steps and resumed play. The editor document stayed unchanged. These checks exercised the panel and renderer programmatically.

## Performance

AMD Ryzen 7 250, 16 logical processors · NVIDIA GeForce RTX 5060 Laptop GPU, 8151 MiB, driver 621.47 · Vulkan · 1280 × 720 · 32-layer remastered pack.

Each pair reads **dry before → heavy rain after**. GPU time rose by 0.105–0.294 ms across the four held views. The lower CPU times in some wet runs may reflect background load and clock variation. These results do not establish a speedup.

| Scene | Moving median, ms | Moving p95, ms | Fixed CPU encode mean, ms | Fixed GPU mean, ms | Peak RAM, MiB | Peak VRAM, MiB |
|---|---:|---:|---:|---:|---:|---:|
| Traffic | 7.34 → 7.67 | 10.76 → 11.55 | 4.68 → 4.53 | 2.428 → 2.719 | 1148 → 1117 | 1409 → 1409 |
| Highlands | 11.02 → 7.48 | 15.93 → 13.05 | 6.76 → 4.48 | 1.583 → 1.688 | 1055 → 1102 | 1345 → 1345 |
| Sprint | 10.01 → 6.86 | 12.24 → 10.07 | 4.52 → 3.51 | 1.639 → 1.933 | 1152 → 1190 | 1443 → 1443 |
| Pursuit | 9.87 → 7.70 | 11.83 → 10.20 | 4.55 → 3.59 | 2.358 → 2.602 | 1091 → 1258 | 1409 → 1409 |

Two separate measurements use 60 presentation steps per simulated second. Both exclude video encoding and audio output. The **moving** test measures the time from physics input to render submission and presentation feedback with vsync disabled, including normal streaming. It excludes the first 60 frames and performs no screenshot readback inside the timer. The **fixed** test holds the camera and vehicle pose after a gameplay frame. It warms up for 40 draws, then synchronously waits for the GPU on each draw for six seconds. CPU encoding and GPU timestamps are separate parts of that workload. The moving and fixed measurements answer different questions and should not be added.

RAM is the highest sampled process working set in the fixed interval. VRAM is the highest sampled total on NVIDIA adapter 0 and includes other allocations on that adapter. The CSV also includes private memory, process CPU time as a percentage of all logical processors, adapter utilization, percentiles and sample counts. One pair per scenario gives a short comparison. Background work, shader caches, clocks, collisions and asynchronous sector completion can affect the measurements. The traces cannot establish long-session memory stability.

The camera metadata matched exactly between the two builds at all four fixed benchmarks. At 60 steps per second, the traffic encounter played out differently from the 30 fps video. Its fixed benchmark pose is about 34 m earlier on the road than the comparison still. Use the PNGs for the visual comparison and the matched 60-step pairs for performance.

## Repeat the measurements

Set `NFS_MW_ROOT` to the local installation and `ROCKPORT_FFMPEG` to an FFmpeg executable with libx264 or NVENC for video. Run from the repository root into fresh output directories.

```powershell
cargo build --offline --release -p rockport-runtime --example weather_replay
./tools/weather-replay.ps1 -OutputDir target/rain-video -Mode video -Scenes detail,pursuit,tunnel,sprint,road,transition
./tools/weather-replay.ps1 -OutputDir target/rain-bench
./tools/weather-replay.ps1 -OutputDir target/rain-cycles -Mode bench -Scenes auto
./tools/weather-replay.ps1 -OutputDir target/dry-bench -Rain 0 -Wetness 0
```

The last command measures the current build with rain disabled. The archived before measurements use the pre-change build. Video mode temporarily writes a raw RGBA file for each clip, up to about 2 GiB, then retains the MP4, PCM, screenshots and telemetry. The timing column in the video logs includes file writes and readback. Use the dedicated benchmark runs for frame timings.
