# Rain in Rockport

[Compare gameplay](../../analysis/weather/index.html) · [Benchmarks and recordings](../../analysis/weather/README.md) · [Original PC weather evidence](WEATHER-EVIDENCE.md) · [Rain and streaming checks](M13-STREAMING.md#current-road-and-terrain-streaming)

## Try a shower

1. Open **Run Rockport Editor.cmd** and load a Rockport scene. In **Graphics → Weather**, choose **Heavy**. The default response reaches about 99% in 4.6 seconds. The sky changes more slowly. Watch the road during the next half minute as pools form.
2. For a repeatable image, stop the day/night cycle, choose a time and set **Rain transition** to zero. Enable **Hold surface wetness** and drag **Wetness**. At full storage only the lowest patches fill. The **Rain wind** and **Wind direction** sliders control air velocity in metres per second and degrees from +X toward +Z.
3. To watch it dry, clear **Hold surface wetness**, move **Minimum wetness** to zero and select **Dry**. Fresh impacts stop first. Wet tire noise, spray and reflections persist. Resume **Auto** to follow regional weather. The editor leaves the world document alone.

The standalone game and Free Roam start in Auto. An automatic shower may take a few minutes to arrive. The weather clock advances with the rendered world. Showroom views have separate lighting and hold the world clock. Weather is presentation state shared by racing, career, police, traffic and free driving. It does not modify collision, vehicle tuning, AI decisions, saved progress or event outcomes.

## What drives the scene

The [formats reader](../../crates/nfsmw-formats/src/weather.rs) reads regional rain and cloud targets, gates, fog rows and exclusion polygons once from `TRACKS/L2RA.BUN`. The [renderer](../../crates/nfsmw-render/src/weather.rs) follows the periodic PC weather branch with a chosen 288-second starting offset and soft edges around the rain interval. Without readable weather data it uses a representative fixed regional profile and mesh cover. Manual rain targets bypass the regional timing. The independent rain and cloud filters use continuous equivalents of the original one- and ten-second time constants.

The film approaches saturation using the original 0.005 response at an assumed 60 updates per second. Excess rainfall collects on near-horizontal paving. Sun, wind and the remaining cloud cover influence drying. A deterministic world-space field places depressions across sector boundaries. The same function runs in Rust at the wheels and in WGSL on road fragments. It estimates storage in low spots. There is no fluid flow solver or modification of source geometry.

The topmost surface of nearby resident triangles and native exclusions determines where precipitation can reach the ground. Rain trajectories wrap around the camera in world space, with integrated wind, drop-specific terminal speed and projected camera motion. Depth testing rejects occluded fragments before the HDR resolve. Fresh lens deposition and body impacts respect shelter separately. Existing moisture clears over time. The HUD is drawn after lens refraction.

The [water layer](../../crates/nfsmw-render/src/weather/wet.wgsl) is applied once after the material textures, detail normals and roughness. It has its own Fresnel response with normal-incidence reflectance 0.0204. Damp concrete darkens and retains its grain. Its thin film reflects much less light than wet asphalt. The CPU wheel queries and shader scale stored water by 1.0 for asphalt, 0.58 for concrete and 0.76 for stone paving before checking the basin height. Slopes limit pooling. Soil absorbs water with very little gloss. Bare metal retains its colored specular response under a separate water layer. These values are tuning choices for the material classes identified by the engine.

Only local pools smooth the underlying aggregate and receive sharp screen-space reflections. Broader wet highlights use roughness-filtered probe samples or the analytic sky. Sun, local lights, vehicle optics and live police banks still illuminate these materials. A source missing from the view and probe cannot produce an exact reflection. Screen edges, thin geometry, partial occlusion and subpixel lights can lose reflections.

The [weather mixer](../../crates/rockport-runtime/src/audio_weather.rs) decodes two rain recordings from `SOUND/IG_GLOBAL/FX_Rain_MB.abk` and the two weather wind recordings from `WIND_00_MB.abk`. It prepares a 12 ms equal-power overlap inside each source loop before playback. Above 1% intensity, rain level and the balance between recordings follow the forecast with a 75 ms smoothing time. Wind follows precipitation and wind speed. Shelter attenuates and filters the mix. Wheel contact and passing vehicles use independent playback of the first rain recording, including a short gain rise on entering a puddle. Wet tire wash can outlast a shower. The **Effects** control scales weather.

The runtime logs missing or invalid banks once per load. Without a valid rain event the weather channel stays silent. Without the wind event only wind is omitted. No generated rainfall, procedural taps or replacement noise are mixed. The separate drivable civilian preview still has its audio device disabled. [Original PC weather sound](WEATHER-EVIDENCE.md#original-pc-weather-sound) lists the verified events and remaining uncertainties.

## Quality and resource bounds

| Control | Low | Balanced | High |
| --- | ---: | ---: | ---: |
| Falling trajectories at full rain | 4,500 | 11,000 | 21,000 |
| Impact sprites | 320 | 900 | 1,800 |
| Spray instances per nearby tread | 12 | 28 | 52 |
| Wet road reflection tracing | Probe or analytic sky | 14 steps | 26 steps and 4 refinement steps |

There are 16 tread slots. The three particle types share one instanced draw with at most 23,632 quads. No rain textures enter the streamed texture cache. A 256 × 256 RG32F rain shadow uses 512 KiB of GPU memory and a 512 KiB CPU mirror. It covers 128 metres, moves in 8-metre increments and refreshes when scenery visibility or residency changes. Filtered CPU triangles follow each mesh's lifetime. Light probes, the HDR buffer, surface normals and scene depth already belong to the renderer. **Particles** disables the instanced draw. Low lighting disables screen tracing, and the reflection strength slider still applies.

The 0.5-metre height field can miss small overhangs and approximate thin roof edges. Upper surfaces control stacked decks. The field only models local precipitation, and far-away surfaces receive the global film. Wetness storage and vehicle bead history follow the local weather system. They do not maintain a separate persistent simulation for every road cell or vehicle. Nearby spray relies on imported tread geometry. The [measurement report](../../analysis/weather/README.md) describes the tested hardware, scene coverage and limitations.

## Verification

Run these commands with `NFS_MW_ROOT` pointing at the installed game. The GPU test requires an available wgpu adapter.

```powershell
cargo check --offline --workspace --all-targets
cargo test --offline -p nfsmw-formats --lib weather -- --include-ignored
cargo test --offline -p nfsmw-render --lib weather:: -- --include-ignored
cargo test --offline -p rockport-runtime --lib audio_weather -- --include-ignored
cargo test --offline -p rockport-game settings::tests
```

To repeat the [editor check](../../analysis/weather/editor.png), choose an unused capture directory and run the following in a new PowerShell session.

```powershell
$env:ROCKPORT_WEATHER_SMOKE = '1'
cargo run --offline -p rockport-editor -- --smoke-test target/rain-editor
```

For captures, `ROCKPORT_CAPTURE_RAIN` fixes intensity and cloud coverage, and `ROCKPORT_CAPTURE_WETNESS` supplies initial film and pool storage. Values are normalized from zero to one. `ROCKPORT_WEATHER_STEP` sets the weather time per rendered frame in seconds. The [replay tool](../../tools/weather-replay.ps1) scopes these overrides to its runs. Leave them unset for ordinary gameplay.
