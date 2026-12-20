# Modern Chase Camera · second comparison

[Watch the comparison](modern-chase-refined.mp4) · [Camera code](../../../crates/rockport-runtime/src/modern_chase.rs) · [Replay](../../../crates/rockport-runtime/examples/modern_chase.rs) · [Earlier comparison](../README.md)

Press **C** while driving to switch between Modern and the selected Most Wanted 2005 camera. Close remains the default. The editor has a **Modern Chase Camera** checkbox in Play mode. To start in Modern, run `cargo run --offline -p nfsmw-drive -- --rockport --chase-camera modern`.

## Reading the footage

The silent 60 fps edit places the new Heat clip on the left and GPU recordings from playable Rockport on the right. The top clocks show source time. The lower readouts are Rockport speed, vertical FOV and horizontal camera distance. The 59.94 fps reference advances one frame per output frame. The two full views are each scaled to 960 × 540. Cuts align maneuvers across different vehicles, roads and speeds.

| Comparison time | Heat source frames, inclusive | Rockport source frames, inclusive | Action |
| --- | --- | --- | --- |
| 0.00 s | 20–307 | Road 40–327 | Launch |
| 4.80 s | 480–743 | Road 328–591 | Sweeping bend |
| 9.20 s | 2358–2485 | Road 592–719 | High speed |
| 11.33 s | 2486–2655 | Road 720–889 | Emergency braking in Rockport |
| 14.17 s | 2656–2805 | Road 890–1039 | Heat exits the turn as the BMW settles at rest |
| 16.67 s | 4795–5034 | Turn 168–407 | Sharp turn alongside handbrake slide and countersteering |

The scripted driver uses ordinary throttle, brake, steering and handbrake inputs. The simulation sets the resulting vehicle pose and speed. Each capture advances two 120 Hz ticks and samples the presentation halfway between the last two ticks. The [road run](road.csv) peaked at 268.552 km/h, spent 106 frames above 250 km/h and braked from 12.00 s to a stop at 14.78 s. The [turn run](turn.csv) reached 15.917° of sideslip. Neither log recorded a collision or boundary block. The right panel is an offline gameplay capture with streaming waits, so playback speed does not measure live performance.

## Reference analysis

[Frame measurements](reference.csv) cover all 7,194 frames of `ytcuttr_clip_00-01-30_00-03-30.mp4`. The [tracker](measure.cjs) found plausible lamp pairs in 6,668 frames and left 526 blank. It groups adjacent red pixels, scores pairs by size, symmetry and position, and records the distance and midpoint between their centroids in a 640 × 360 image. Reflections, exhaust flashes, other cars, a countdown overlay and view changes can produce missing or incorrect matches. The table uses medians from inspected chase sections. Positive Y runs down the screen.

| Phase | Heat time (s) | Rockport time (s) | Lamp spacing (px), Heat / BMW | Midpoint Y (px), Heat / BMW |
| --- | --- | --- | --- | --- |
| Before launch | 0–0.5 | 0.5–1 | 175 / 146 | 261 / 272 |
| Early pullback | 1.4–1.6 | 1.7–1.9 | 118 / 115 | 257 / 257 |
| Accelerating | 2–2.5 | 2.3–2.8 | 103 / 99 | 251 / 247 |
| Fast straight | 33.5–37.5 | 10.4–12 | 117 / 96 | 246 / 251 |
| Braking | 42–43 | 12.5–13.5 | 134 / 131 | 225 / 231 |

Heat's fast straight held the midpoint within 318.7–323.1 px horizontally for the central 90% of frames. In the 81–84 s turn it moved to a median of 288.6 px. These observations motivated small steering response near center and a larger, slower lateral movement through sustained turns. The BMW's fast section measured 323.5–326.3 px. Its banked bend reached a median of 288.4 px. The separate handbrake slide is shorter and less pronounced on screen than Heat's turn. Camera distance and lens angle cannot be identified separately from lamp spacing. Different body widths, grades, speed and brake lights also affect apparent size.

## Changes and checks

- The previous camera and vehicle could advance at different rates. Modern now advances its critically damped springs once per physics tick, then interpolates the eye, target, up vector, FOV, body, steering, wheel spin and suspension together. The desktop and editor pass the remaining fraction of a physics tick. Classic retains its original scheduling and projection.
- The camera follows travel direction through small steering corrections. A sustained slide gives the nose more influence. Pitch follows the path grade at speed and vertical movement is bounded. Independent lateral, heading, roll, acceleration and cruising responses replace the periodic vibration.
- The first pass left little bumper clearance. The second pass added 1.25° of downward pitch at idle and smoothed the rate of direction change before the steering dead zone. The observed vertical FOV went from 38.5° at rest to a peak of 49.95° under load, then 47.78° before braking and 41.77° a second later. It returned to within 0.1° of rest by 15.78 s. The largest single road-frame change was 0.207°.
- All 570 shared road samples matched the previous replay's logged speed and XYZ position to CSV precision. The installed-asset test also compares the full vehicle state after identical throttle input in Modern and Classic and verifies restoration of the selected Classic view.

### High-speed screen movement

For a repeatable indicator of jitter, take the RMS of successive second differences `p[i+2] - 2p[i+1] + p[i]` in rear-lamp midpoint position. Use frames 312–359 of the 30 fps run and corresponding odd frames 625–719 of the 60 fps runs. All 48 positions in each series had detections. This measure includes road motion, lighting, pixel quantization and tracking error. It cannot isolate camera rotation or prove zero jitter.

| 30 Hz sample series | Horizontal (px) | Vertical (px) |
| --- | ---: | ---: |
| [Previous Modern](../road-framing.csv) | 1.025 | 1.499 |
| [First refinement pass](pass1-road-framing.csv) | 0.571 | 0.892 |
| [Final pass](road-framing.csv) | 0.401 | 0.817 |

### Rendering cost

Scenery blur fades in from 90 to 270 km/h. The existing HDR resolve projects player velocity over a fixed exposure and takes two additional samples for eligible pixels. Depth excludes the 3.2 m region around the player. The sky and HUD bypass this effect. This approximates translational motion and does not compute per-object velocities.

Compare the first pass at 258.4 km/h with [blur disabled](blur-off1.png) and [blur enabled](blur-on1.png). The rear plate region (x 622–689, y 485–509) changed by at most one 8-bit level per channel in this pair. Scenery and reflections can vary between captures. Repeated GPU timestamps for this single 1280 × 720 view on an RTX 5060 Laptop GPU using Vulkan gave the following results. The second pass changed pitch, steering filtering and presentation sampling, with the same blur shader.

| Blur | Samples | Median ms | 95th percentile ms |
| --- | ---: | ---: | ---: |
| Off | 521 | 1.342 | 1.516 |
| On | 580 | 1.348 | 1.513 |
| On | 570 | 1.347 | 1.511 |
| Off | 571 | 1.338 | 1.503 |

The difference between the averages of the two medians was 0.0075 ms. This is a fixed-view GPU measurement, with no guarantee for other hardware, streaming loads or resolutions.

## Reproduction

With `NFS_MW_ROOT` set to the installed game, use fresh output directories. Each video writes raw 1280 × 720 RGBA at 60 fps plus a CSV. Allow about 5.8 GB for the two recordings.

```powershell
cargo run --offline -p rockport-runtime --example modern_chase -- target/new-road road --video
cargo run --offline -p rockport-runtime --example modern_chase -- target/new-turn turn --video
$env:ROCKPORT_GRAPHICS_BENCH='1'
cargo run --offline -p rockport-runtime --example modern_chase -- target/new-bench road --bench
ffmpeg -i C:/Descargas/ytcuttr_clip_00-01-30_00-03-30.mp4 -vf scale=640:360 -pix_fmt rgb24 -f rawvideo target/heat.rgb
node analysis/modern-chase/refined/measure.cjs heat target/heat.rgb target/ref.csv
ffmpeg -f rawvideo -video_size 1280x720 -pix_fmt rgba -framerate 60 -i target/new-road/video.rgba -vf scale=640:360 -pix_fmt rgb24 -f rawvideo target/new-road.rgb
node analysis/modern-chase/refined/measure.cjs rockport target/new-road.rgb target/framing.csv
```

The runtime, renderer and desktop library suites passed (196, 108 and 6 tests respectively). The camera and Modern filters also passed with ignored tests included (13 and 7 respectively). Those filtered runs overlap the library suites. The tests include 144 Hz presentation across zero-tick frames, minor corrections at 270 km/h, angle wrapping, reset, obstruction release and braking recovery. The standalone driver and editor built successfully, and the runtime and renderer examples passed Cargo check.
