# Rockport lighting and shadow range

[Drag across four matched captures](index.html) · [Frame timings](benchmarks.csv) · [Driving runs](driving.csv)

At 317.6 km/h the BMW approaches the same hill in three lighting conditions. Compare the sidewalk and tree crowns at the crest. Highway 4 shows how the budget behaves when a tunnel contains more lamps than the renderer can select.

| View | Before | After |
| --- | --- | --- |
| Night | [Original](before/night.png) | [Extended lighting](after/night.png) |
| Daylight | [Original](before/day.png) | [Two cascades](after/day.png) |
| Sunset | [Original](before/sunset.png) | [Combined](after/sunset.png) |
| Highway 4 | [Original](before/tunnel.png) | [Extended tunnel lighting](after/tunnel.png) |

## Cause and implementation

The emissive material could draw a bulb long after its illumination disappeared. A 120 m cutoff and the nearest 16 slots on Balanced made lamps compete with headlights, taillights and tunnel spots. The single 128 m wide sun map followed a point 18 m ahead of the camera. Shadows faded to full light near its boundary, often just one block away.

- Street and tunnel lamps now share a 32 × 32 grid of 32 m cells. Each cell stores a bit mask of overlapping lights. The shader visits the set bits for the receiving surface. Padding the view test keeps the pools of offscreen lamps. The default range fades from 270 to 360 m. Under pressure the fade ends at the first excluded light. The separate traffic, vehicle, material and reflection paths keep their existing settings.
- The near map retains its 2048² resolution. The 1536² far map uses resident static casters, omits subtexel objects and reuses existing terrain LODs. It updates on movement, sun rotation, a distance change, or a change in the static caster set. Its margin covers the maximum camera travel between refreshes. Edge and receiver distance control the overlap. A second fade ends at 280 m by default. Vehicles, small ground cover and individual outcrop instances cast in the live near pass.
- At 300 km/h the three-second prediction covers 250 m instead of 180 m. It samples intermediate visibility regions and ranks their owners after current scenery. The camera still selects visible scenes. Player support, pursuit priority, the 42-package limit, 384 MiB source budget and per-frame GPU upload limits remain in effect.
- Each sector caches shadow draw commands in groups of 64. Two masks identify the selected meshes and terrain LODs for each cascade. A change rebuilds just the affected group. Eviction releases the bundles with the sector.

## Gameplay checks

The saved reference build used the pre-change renderer and streamer with the same input harness. Both builds used installed Rockport assets, the BMW simulation, chase camera, HUD and normal GPU publication. Each run waited for initial residency, then processed two 120 Hz physics ticks per presented frame for 120 frames. The harness initialized the speed and held the throttle. It captured every 30th frame. The first 84 frames in each 350 km/h street start were at or above 300 km/h. The car slowed during the run and contacted scenery near the end. The three gallery street frames precede contact. These are short scripted drives, not a sustained speed test or a manual playthrough.

All seven initial drive pairs matched the camera eye and speed at all 120 samples, with identical view-projection matrices and visible triangle counts at all four captures. Prefetch changed which other sectors were resident. Other stationary checks covered the crossing, Highlands, Highway 4 and North Junction. Each stationary pair matched the camera matrix, streamed bytes and sector IDs. Wind and asynchronous uploads can differ between runs.

At frame 60, Balanced selected all 39 visible or overlapping lamp candidates at night. At frame 30 in the daytime tunnel it selected 96 of 133 with a fade endpoint of 258.8 m. Measurements below are mean display luma of the original 1280 × 720 PNGs, using 0.2126 R + 0.7152 G + 0.0722 B on 8-bit values. Rectangles are x, y, width, height from the top left.

| Sample | Rectangle | Before | After |
| --- | --- | ---: | ---: |
| Night, left pool at crest | 704, 241, 45, 9 | 26.97 | 59.17 |
| Night, right sidewalk | 805, 242, 36, 7 | 22.27 | 73.21 |
| Day, distant trees | 760, 182, 50, 46 | 126.36 | 107.03 |
| Sunset, right sidewalk | 805, 242, 36, 7 | 86.85 | 100.23 |
| Night, BMW rear glass and paint | 470, 410, 350, 200 | 68.50 | 68.50 |

## Performance

RTX 5060 Laptop GPU, Vulkan driver 621.47, Cargo development profile, 1280 × 720. The fixed view used the same 26 sectors and 205,296,244 streamed GPU bytes. Each run warmed up for 40 frames and timed six seconds of synchronized offscreen rendering with GPU timestamps. Frame time includes CPU encoding, submission and GPU completion. It excludes streaming, presentation, PNG export and startup. A stationary camera and fixed sun allow the far map to stay cached after warmup.

| Balanced | Mean frame ms before → after | P95 ms before → after | Mean GPU ms before → after |
| --- | ---: | ---: | ---: |
| 15:30 | 10.86 → 6.66 | 14.37 → 9.85 | 1.14 → 1.11 |
| 17:39 | 10.27 → 8.38 | 13.89 → 11.64 | 1.39 → 1.31 |
| 23:00 | 8.73 → 10.43 | 12.11 → 14.49 | 1.17 → 2.60 |
| 23:00 repeat | 8.52 → 10.43 | 12.27 → 14.22 | 1.31 → 2.59 |

The night slowdown repeated. The [reference](before/night-clocks.csv) reported a 9001 MHz memory clock in 14 of 19 samples, while the [updated build](after/night-clocks.csv) reported 810 MHz in all 19. Columns give graphics MHz, memory MHz, watts, utilization percent and device memory MiB. These measurements cannot isolate shader cost from laptop clock changes. The extra Depth32Float map costs 9 MiB, plus about 20 KiB for grid data. Device-wide sampling showed 584 MiB in both builds and cannot resolve per-process allocations.

On High at 23:00, both runs reported 810 MHz memory clocks throughout. Mean frame time went from 12.33 to 12.53 ms and mean GPU time from 2.80 to 2.73 ms. Low passed a separate rendering smoke check.

### In motion

The CSV rows marked `before` use the original renderer. The `after` rows include the light grid, cascades and streaming changes. The `cached` rows add the final shadow command cache. Night skips both shadow passes, so the night results use the unchanged night path from the second build.

| Drive | Median ms before → final | P95 ms before → final |
| --- | ---: | ---: |
| Street, 15:30 | 15.51 → 9.54 | 22.30 → 18.09 |
| Street, 17:39 | 11.31 → 9.55 | 16.30 → 19.27 |
| Street, 23:00 | 15.67 → 9.58 | 27.92 → 14.91 |
| Highway 4, 15:30 | 9.77 → 8.47 | 18.40 → 14.43 |
| Highway 4, 17:39 | 11.42 → 8.66 | 18.61 → 14.44 |
| Highway 4, 23:00, repeat | 9.27 → 8.44 | 14.40 → 13.86 |

Driving times include simulation, uploads and presentation. They exclude PNG readback, which still gives the worker extra time every 30 frames. Some initial runs overlapped compilation. The first Highway 4 night P95 rose from 15.05 to 28.22 ms. The table uses the repeat without compilation. Sunset street P95 rose again on a repeat without compilation, from 16.56 to 23.85 ms before command caching. Caching reduced that to 19.27 ms, still above baseline. Short runs and variable clocks limit conclusions about sustained performance.

### Reproduction

From the repository root with `NFS_MW_ROOT` set, run this PowerShell sequence for the outdoor night approach. Use hours 15.5 or 17.65 for daylight or sunset. For the tunnel use `highway4` and an initial speed of 310. Choose a fresh directory for each pass.

```powershell
cargo build --offline -p rockport-runtime --example graphics
$env:ROCKPORT_CAPTURE_QUALITY = 'balanced'
$env:ROCKPORT_CAPTURE_SITE = 'street'
$env:ROCKPORT_CAPTURE_HOUR = '23'
$env:ROCKPORT_START_KMH = '350'
$env:ROCKPORT_DRIVE_FRAMES = '120'
& ./target/debug/examples/graphics.exe target/range-drive
$env:ROCKPORT_START_KMH = $null
$env:ROCKPORT_DRIVE_FRAMES = $null
& ./tools/graphics-benchmark.ps1 target/range-bench
```

The captures establish visible improvements at sampled times and locations. They cannot rule out every abrupt change on unloaded roads, during teleports or at all camera angles. A sector that arrives late can still add light sources and shadow casters inside the fade range.
