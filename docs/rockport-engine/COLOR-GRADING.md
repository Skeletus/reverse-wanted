# Rockport color grading

[Graphics controls](GRAPHICS.md#color-grading) · [Player settings](M12-SETTINGS.md) · [Weather research](WEATHER-EVIDENCE.md)

## Evidence from the original PC build

This is static analysis of the installed 32-bit PC executable. Addresses are virtual addresses at base `0x400000`. Track offsets are file offsets. REA `inspect_pe_resources` identified `speed.exe` by SHA-256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`, evidence `ev_383b429e1b4d5973a6b2d4dfc03b8bb514f249444de525e04856a37f94edb92c`. I checked the embedded effect payloads against their REA digests and used Ghidra 12.2 headless with [M5Focused.java](../../tools/M5Focused.java) on a matching read-only project. The local evidence bundle and seed exports are under `target/grading`.

| Question | Observation | Limit |
| --- | --- | --- |
| Pass order | `0x6c1c00` reads `g_VisualTreatment` and `g_OverBrightEnable` into separate flags. In `0x6de300` the conditional path prepares the scene at `0x6dbec0`, filters it at `0x6dbfe0`, then can draw lens rain, a screen filter at `0x6d3850`, visual treatment at `0x6d53d0` and overbright at `0x6dc040`. | Graphics flags and technique selection affect which passes actually run. |
| Color and exposure | The visual treatment effect at file offset `0x5647f8` declares a spline, gain map, black and color bloom, desaturation, brightness, detail and vignette. `0x6d4dc0` resolves the named parameters. `0x6d4ef0` sends brightness as 1 plus the value at object offset `+0x174`, and vignette from `+0x17c`. | These uploads do not show metered auto-exposure or establish one fixed brightness. |
| Color correction | `0x6d3850` interpolates four channel controls between vectors initialized to 0.5 and 0.2. `0x6c3570` rebuilds packed lookup textures with initialized dimensions 32×32 and 256 entries. The screen filter at `0x55d2b0` declares gain, ramp, saturation, tint and blend. | The effects have multiple techniques. A parameter name alone does not establish the final transfer curve. |
| Bloom | The stored repeat count at `0x8f9474` is 2. The two four-tap calls in `0x6dbfe0` use perpendicular kernels at `0x8f9530` and `0x8f9500`, with weights 1/3 at ±1.5 and 1/6 at ±3. The separate overbright effect at `0x55bcb8` declares offset and greyscale. | Offsets are in filter coordinates. The apparent radius depends on render-target scale. |
| Adaptation | `0x6c83d0` clamps a scalar from object offset `+0x188` over 0.14–0.677 and multiplies its normalized position by one minus the view's cloud value at `+0x290`. `0x6d4ef0` uses that result at `0x8fae64`. Its ordinary branches interpolate desaturation parameters from 0.9 toward 0.5 or 0.8, and black bloom multipliers from 0.6 toward 0.55 or 0.8 toward 0.5. The bloom tint uses luminance weights 0.2125, 0.7154 and 0.0721. | The precise meaning of the first input and dynamic overrides remain uncertain. These are shader inputs, not percentages of final image desaturation. |
| Time and light | `0x768c20` identifies Midday and Sunset. `0x503790` selects the corresponding hash using `0x768ca0`. `0x6c0b60` hashes midday gradient, cloud and environment layers. The sky and world effects declare sun color and scattering parameters. | These paths do not demonstrate a continuous 24-hour curve. Rockport supplies its own cycle and night response. |
| Atmosphere | `0x758100` updates rain and cloud separately. `0x753d90` uses rain or one third of cloud cover in dry conditions for regional fog. In the installed `TRACKS/L2RA.BUN`, normal fog's range channel spans 200–243 and rain fog's spans 55–75. | The [weather reader](../../crates/nfsmw-formats/src/weather.rs) and Rockport's own extinction model remain active. |

Ghidra's `0x88b250` and `0x88b2b0` register **Screen Tint SunRise** and **Screen Tint Midday**. Their case-sensitive hashes are `0x7de9bae7` and `0x9f9e2836`. The track's `0x8003b601` records contain one three-float row each, RGB **219, 206, 87** at `0x37358` and `0x373c8`. Two adjacent unnamed rows contain 219, 186, 87. The first two rows inform the highlight ratios. Their direct contribution to the recorded frames remains unverified.

## Renderer choices

The [world resolve](../../crates/nfsmw-render/src/resolve.wgsl) uses analytic curves in the existing HDR pass. It adds distance- and direction-dependent scatter after regional weather, biases the existing bright taps toward warm light, then retains lens refraction, exposure and the fitted tone map. The display transform separates shadows, midtones and highlights, rolls bright channels toward white and attenuates corners. Classic uses more contrast and desaturation. Remastered allows more of the existing sky and surface color through. The world still presents in SDR.

The [lighting uniform](../../crates/nfsmw-render/src/graphics.rs) adds one four-float vector per frame. Its components hold user strength, the Classic selector, daylight attenuated by smoothed cloud, rainfall and shelter, and the low-sun response. Direct scenery sunlight and leaf pigment change before shading. The existing clear-coat tag limits paint to 12% of the selected post effect, including with reflections off. It works independently of car name, camera, and screen position. No extra texture, pass, scene copy or bloom tap is needed. Low keeps bloom disabled. Modern and zero intensity bypass the treatment.

The HUD draws after world resolve. Menu art, the showroom and editor widgets use their own rendering paths. Transparent edges can still reveal a different background through the same UI color.

### Classic 2005 at low sun

At grazing angles the extra sunlight used for dry paving could drive all three channels toward white on wet roads. The [surface shader](../../crates/nfsmw-render/src/shader.wgsl) now eases that boost out as the water film thickens. The resolve compresses bright incident light before tone mapping, with a stronger response on the existing wet-surface tag. This leaves a visible reflection and keeps the road darker than the sky.

The Classic curve gives shaded scenery a brown tone and retains amber in the midtones. Near sunset, the existing bloom taps also measure how much sky shows between branches. That coverage softens edges near the sun. A small, stationary grain breaks up smooth gradients. The clear-coat tag excludes painted panels from these refinements. Weather, shelter, sun elevation and the user slider control the response. Modern and Remastered retain their existing curves.

## Camera and lighting comparisons

The [capture script](../../tools/grading-comparison.ps1) holds the camera, wind, probe, weather and simulation clock fixed across five captures at each site. For the four game recording frames it uses the [recording projection](../../analysis/m5/chase-camera-video/README.md). The camera poses and light settings are estimates. The source video has no frame-by-frame telemetry for the camera, sky, exposure or weather. Only the Rockport comparisons have identical inputs.

| Scene | Reference | Alignment and lighting |
| --- | --- | --- |
| `rosewood` | [27 s](../../analysis/m5/gameplay-video/one-second/frame-000027.000.jpg) | Rosewood Centro safehouse. Placement follows the safehouse respawn marker `0xed80f668`. Clear morning at 10 h. |
| `trees` | [42 s](../../analysis/m5/gameplay-video/one-second/frame-000042.000.jpg) | City Hall approach. Tower, wall and fence aligned at 11.4 h. |
| `bus` | [44 s](../../analysis/m5/gameplay-video/one-second/frame-000044.000.jpg) | Shelter, adjacent buildings and road at 11.5 h. |
| `cafe` | [62 s](../../analysis/m5/gameplay-video/one-second/frame-000062.000.jpg) | Midday at 13 h. Section 165 parasols 54–56, speed sign 95, mailbox 76 and meters along the curb constrain the view. |
| `sign` | Supplied Rosewood screenshot | Approximate exit in section 219. The sign, road and BMW anchor the framing. A +83° sun direction offset at 16.7 h puts the backlight just left of the sign. Wetness is 0.68. Trees and reflected geometry differ. |
| `sunset` | Supplied junction screenshot | Lighting reference only. The precise junction is uncertain. The test uses the default street at 17.2 h with wetness 0.65. |
| `day`, `cloudy`, `rain`, `night` | Rockport controls | Same chase camera at 15.5 h with clear sky, 95% cloud or 86% rain, then at 23 h with clear sky. The rain view also sets wetness to 0.9. |

The first comparisons showed dark pavement and a yellow midday sky. The revisions increased the direct component on paving and moved more of the sky tint to low sun. Backlighting falls off with angle and distance and is limited near the horizon for road visibility. In dry tunnels the camera queries track cover polygons without rasterizing the precipitation grid.

Mean RGB from the 1280×720 captures, sampled every second pixel in both axes, rounded to the nearest code value. Coordinates are the upper left corner and size. Changes in material and geometry also affect each sample.

| Region | Recorded game | Modern | Classic 2005 | Remastered 2005 |
| --- | --- | --- | --- | --- |
| Café pavement (346,429) 111×42 | 253,254,217 | 135,138,136 | 236,218,144 | 197,186,149 |
| City Hall road (332,512) 136×112 | 223,209,135 | 79,82,81 | 190,169,109 | 126,119,95 |
| Shelter shade (196,288) 121×60 | 24,26,22 | 61,61,63 | 61,53,41 | 63,59,56 |
| BMW trunk (689,634) 92×18 | 200,203,171 | 171,179,189 | 177,180,175 | 175,180,182 |

The recorded pavement is still brighter and the shelter is darker. Classic brings the sunlit road toward the recorded palette while leaving more shadow detail and a more neutral car. Remastered keeps the weaker direct gain and a wider range of local colors.

### Rosewood exit refinement

These samples compare the supplied image with Classic at 100% before and after the low-sun adjustment. Both Rockport captures used the same camera, sun direction, time and road wetness. They came from separate runs, so foliage and reflections can move.

| Region | Supplied image | Previous Classic | Refined Classic |
| --- | --- | --- | --- |
| Backlit road (729,418) 170×33 | 183,142,56 | 248,232,182 | 201,159,69 |
| Distant haze (811,328) 98×60 | 190,150,68 | 229,194,120 | 193,144,57 |
| Shaded asphalt (981,575) 209×105 | 47,30,6 | 41,36,29 | 42,27,7 |
| Left roadside (119,245) 172×134 | 79,46,8 | 97,73,46 | 80,49,14 |

The road reflection remains broader and brighter than the reference. The silver and blue panels were checked against the earlier Rockport car because the supplied screenshot has a much warmer finish. All 180 pixels in the blue sample at (659,541) over 9×20 pixels matched the previous Classic capture. The 18×8 silver sample at (624,524) had a mean absolute difference of 0.20 per channel on a scale of 0–255. The same silver region changed by 0.19 in Modern across the two runs.

## Reproduce

Run in PowerShell at the repository root with `NFS_MW_ROOT` set to the installed PC game. The comparison uses the active environment pack. The measurements here used Remastered environment assets and Balanced graphics. The environment pack and the grading preset are separate settings.

```powershell
cargo build --locked --offline -p rockport-runtime --example graphics
.\tools\grading-comparison.ps1
.\tools\grading-comparison.ps1 -Scenes day -Benchmark
cargo test --locked --offline -p nfsmw-render -p rockport-game -p rockport-editor -- --include-ignored
```

Look under `target/grading/final-<scene>` for `environment.json` and `street-{modern,classic,remastered,half,zero}.png`. The last two frames use Classic at 50% and 0%. The script checks the PNG hashes and fails if Modern and zero differ or the other three frames are indistinguishable. Use `-Scenes sign,cafe` to repeat just those two camera setups.

## Verification on 15 December 2026

The renderer, game and editor suites passed 222 tests, including the installed asset tests. The release game and development editor both built. Across all ten scenes, the Modern and Classic 0% PNGs had identical SHA-256 digests. Each scene had four distinct images across the five captures.

The same hash checks passed on the daytime street at Low with the current environment at 1280×720 and High with the Remastered environment at 1920×1080.

In the five street conditions I checked the minimap arrow at (145,569) over 5×5 pixels and the speed display at (1110,595) over 34×8 pixels. All 297 sampled pixels per scene matched across the five settings. The translucent instrument housing shows the changing world through it. The [render order](../../crates/nfsmw-render/src/lib.rs) places `hud.draw` after `graphics.resolve`.

### Timing limits of the initial implementation

The [offscreen benchmark](../../crates/nfsmw-render/src/benchmark.rs) uses GPU timestamps around the draw, 40 warm-up frames, then six seconds per preset. It excludes presentation, streaming and PNG readback. The following measurements are for a frozen daytime view on an RTX 5060 Laptop GPU using Vulkan, 1280×720, Balanced and the development capture binary.

| Preset | First run median (ms) | Repeat median (ms) | Repeat p95 (ms) | Repeat frames |
| --- | ---: | ---: | ---: | ---: |
| Modern | 11.951 | 11.343 | 18.706 | 299 |
| Classic 2005 | 3.280 | 8.717 | 18.859 | 310 |
| Remastered 2005 | 2.256 | 8.556 | 17.312 | 316 |

Other work was using the GPU, including 98% utilization immediately before the first capture. The unchanged pre-grading binary's ordinary street median went from 2.193 ms to 11.375 ms between runs. The three presets run sequentially, so these numbers cannot isolate the shader cost or demonstrate a speedup. Repeat on an idle GPU before drawing conclusions about frame budgets.
