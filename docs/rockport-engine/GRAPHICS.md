# Rockport graphics

## Color grading

Choose **Settings → Graphics → Color grading** in the game or open **Graphics** on the editor toolbar. **Modern** is the default. **Classic 2005** has stronger sunlit pavement, darker shade, warm haze and a vignette. **Remastered 2005** keeps more of the local material colors and sky contrast. Both use the active environment pack, current light quality, reflections and rain effects.

**Grading intensity** ranges from 0% (Modern) to 100% (full response for the current light and weather). The game saves the preset and strength in the player settings. The editor previews both live for the current session. Under **Time of day**, **Sun direction offset** rotates the light and shadows for reference framing. Its default is 0°. Neither preset moves the sun.

See the [original PC evidence and camera comparisons](COLOR-GRADING.md) for the recovered controls, shader design and capture procedure.

## Rain and wet roads

Use **Graphics → Weather** to select Auto, Dry, Light, Moderate or Heavy. The
weather panel controls wind, transition time, local film and three quality levels.
See the [weather guide](WEATHER.md) and [gameplay comparison](../../analysis/weather/index.html).

## Rockport environment

Open **Graphics → Environment** to choose which scenery loads the next time you start the editor or Free Roam. **Auto** loads the remaster when a validated local pack is present. **Current** restores the previous renderer. **Remastered** forces the new effects and uses the available material and model files. Restart after changing modes. An explicit `--environment` argument takes priority over `ROCKPORT_ENVIRONMENT`, which takes priority over the saved setting.

The remaster fits new trunk and root geometry to imported trees and adds relief to masonry, siding, glazing and trim. See the [twelve comparison views](../../analysis/remaster/surfaces/index.html) and [coverage and performance report](../../analysis/remaster/surfaces/README.md). To extend an existing 24-layer pack with the new bark and wall textures, run `./tools/install-environment.ps1 -SurfacesOnly` from the repository root and restart.

Individual leaves, needles and branches appear near the camera. More distant trees use simplified geometry and eventually the previous foliage clusters. Tall conifers keep their 3D shape over longer distances. The final 100 building-tagged placements retain their original collision and prop ownership.

See [installation and limitations](../../analysis/remaster/README.md), the [tree and structure comparison](../../analysis/remaster/botany/index.html), [geometry coverage and timings](../../analysis/remaster/botany/README.md), the [earlier shell and forest comparison](../../analysis/remaster/shells/index.html) and the [citywide inventory](../../analysis/remaster/coverage/index.html).

## Graphics controls

Open **Graphics** on the Rockport Editor toolbar. The renderer starts at 15:30 on Balanced. One day lasts 30 real minutes. Use the dawn, noon, sunset or night shortcuts and clear **Run day/night cycle** to hold the light still. Time advances with the renderer clock independently of the simulation. The environment preference persists across sessions. Other graphics settings last for the renderer session. All leave the edited world document alone.

[Tree and pavement comparison](../../analysis/environment/README.md) · [Automotive and dry pavement comparison](../../analysis/materials/README.md) · [Earlier renderer comparison](../../analysis/graphics/README.md)

## Lighting and shadow draw distance

The **Lighting draw distance** slider sets the maximum camera distance to a street or tunnel lamp (100–480 m, default 360 m). Each lamp keeps its original color, beam and physical reach. A lamp outside the view can still light a visible wall. The last quarter of the range fades smoothly. If there are more candidates than slots, the first excluded lamp sets the fade endpoint. Vehicle lights have a separate budget.

**Shadow draw distance** controls the end of the sun shadow fade (80–400 m, default 280 m). Balanced and High blend live close shadows with a coarser map of resident scenery. Low keeps sun shadows disabled. Neither slider forces unloaded scenery into memory. Restore defaults resets both distances.

[Matched driving captures and frame timings](../../analysis/light-range/README.md)

## Police emergency lighting

Dispatched cars alternate red and blue double flashes. A stable offset per vehicle keeps a convoy out of sync. Each model uses its own roof lenses, window strips or wing modules. The helicopter carries downward-facing lights on its pylons. Pausing the simulation freezes both the visible LEDs and their illumination.

The renderer takes the position and direction of each active bank from its vehicle pose. A bank can light the road, foliage, buildings and other cars even when its LEDs are outside the camera view. The paint, clear coat and glass shaders evaluate flashes every frame so a previous pulse cannot linger in the rolling environment probe. Daylight reduces the spill while keeping the LEDs bright. Balanced and High also apply the HDR bloom pass.

Low, Balanced and High allow up to 3, 6 and 8 nearby emergency banks within the existing 8, 20 and 32 traffic lights. Ordinary traffic can use any remaining slots. A 64-direction depth map per active bank approximates occlusion by solid walls at lamp height. Thin objects, moving vehicles and surfaces above or below that slice can still leak light.

With `NFS_MW_ROOT` set, run a four-car pursuit at 22:00 and compare each `-off` image with its matching frame. The control hides only emergency lights at the same simulation tick. The example checks that every unit flashes both colors and at least two cars close to within 20 m of the BMW.

```powershell
cargo run --offline -p rockport-runtime --example police_lighting -- target/pursuit-night 6561
cargo run --offline -p rockport-runtime --example police_lighting -- target/pursuit-tunnel 10068
```

Set `ROCKPORT_CAPTURE_HOUR=13` for daylight or `ROCKPORT_GRAPHICS_BENCH=1` for paired fleet timings. Use `ROCKPORT_CAPTURE_QUALITY` to choose `low`, `balanced` or `high`. Append a group number from 1 to 3 after the lane to inspect front and rear lamp placement across all nine ground models. Use a separate output directory for each run.

## Civilian lighting

Traffic Testing Grounds and on-road traffic use the same body-mounted lenses. The day/night cycle and overhead cover control civilian headlights and position lights. The brake, reverse and signal previews operate on the first scenario car. The player BMW keeps its own headlight controls.

[Compare thirteen views](../../analysis/civilian-lighting/index.html) · [Fleet inspection and GPU results](../../analysis/civilian-lighting/README.md)

## G10.2 terrain and rock formations

The shared renderer subdivides and displaces steep terrain as each sector loads. Eroded ribs and ledges use a shared library of 16 instanced rock meshes. Their size on screen controls detail, and the camera and sun cull them independently. A world-space rock material blends soil and moss into shelves and exposed rock into slopes. The worker keeps open borders fixed and checks original driving surfaces in neighboring sectors before changing a cliff.

The [interactive comparison](../../analysis/g10.2/index.html) shows five matched views including the North Junction cliff by day and night. The [terrain report](../../analysis/g10.2/README.md) documents coverage, frame costs, collision checks, and limits.

## Vegetation and road detail

The shared renderer reconstructs sparse leaf atlases from the installed textures and builds coverage-preserving mipmaps. Nearby crowns receive angled clusters inside their original bounds. The clusters and wind fade with distance. Trunks use a shared ridged bark map. Thin-leaf backlighting responds to the sun and shadow map. Billboard treelines retain their original silhouettes.

Shrubs grow from separate rooted patches, even when distant bushes share a draw. At close range, forked branches carry folded leaves. The two coarser meshes use the same branch masks and stay within the same planting bounds. Road triangles and sign panels in adjacent streamed sectors constrain crown size when the renderer uploads a sector. See the [four matched views](../../analysis/shrubs/index.html) and [placement audit and measurements](../../analysis/shrubs/README.md).

Paving uses a shared 1024² tile with normal slopes, aggregate reflectance and a weathering channel for roughness, patches and cracks. Rotated world-space sampling reduces repetition. Tire polishing uses the original lane UVs. The renderer shares identical filtered textures between resident sectors. Collision, picking and world streaming selection continue to use the source scene.

## What changed

The old forward shader combined two fixed light directions, constant ambient light and one specular exponent for every material. It shaded into the output format. The new path shares the same wgpu renderer across the editor, driving and offscreen capture.

1. **Materials.** At upload, `Surface::classify` maps imported part and texture names to a metallic fraction, roughness, clear coat and surface role. The original texture, tint and vertex color supply base color. The importer keeps the original livery and geometry. At upload the renderer averages near-parallel split normals on the same painted or glass panel. The window panes now blend over the interior. Masks and trim keep their own finish. The shader uses GGX specular lobes, Schlick Fresnel, tinted glass and a second lobe for clear coat. Pavement, road paint and concrete share a world-aligned, mipmapped detail normal texture with aggregate variation in alpha. The blue channel encodes small fractures. Dry paving uses zero metal and a dielectric F0 of 0.035. `GraphicsSettings::wetness` sets the minimum outdoor film. Enabling `weather.lock_wetness` fixes both film and puddle storage at that value. No displacement or collision edits are involved.
2. **Lighting.** The sun direction drives sky, haze, direct light, hemispherical fill and automatic lamps. A stabilized 2048² sun depth map spans 128 m and blends into a cached 1536² scenery map. Street and tunnel lights use a separate 32×32 grid. Vehicle lamp positions follow transformed part bounds. Brake signals are indexed by the same mesh submissions as the poses. The renderer estimates contact occlusion below up to four nearby vehicles and sixteen tread meshes.
3. **Reflections.** A rolling 256²-per-face cubemap captures resident static surroundings. Camera jumps and large time changes refresh all faces. Screen-space rays add visible detail and the sky provides fallback radiance. Offscreen moving objects can be missing and probe updates can lag in motion.
4. **Resolve.** The forward pass writes linear HDR color and surface data to two RGBA16Float targets. The resolve uses scene depth for occlusion and reflections, filters edges, adds thresholded bloom, applies exposure, an ACES-style fitted curve and split-tone grading. The HUD and editor overlays stay outside this pass. The display output remains SDR.

| Quality | Near / far sun filter | Probe refresh per frame | Head and tail lights | Scenery lamps | Screen effects |
| --- | --- | --- | --- | --- | --- |
| Low | Off | Sky only | 6 | 32 | Tone mapping and grade |
| Balanced | 3×3 / 2×2 | 1 face | 16 | 96 | Edge filter, AO, reflections, bloom |
| High | 5×5 / 2×2 | 2 faces | 16 | 128 | Edge filter, AO, reflections, bloom |

Low saves rendering work but keeps the targets allocated for immediate quality switches. Ordinary local lamps do not cast individual shadows. Names are heuristic, so unfamiliar assets can fall back to the base material or lack a light source. Detail normals are generated and the source meshes and texture resolution still limit close-ups.

## Reproduce a capture

Run from the workspace root with `NFS_MW_ROOT` set to the local game installation. Use a fresh output directory for each run. The script samples NVIDIA device counters when `nvidia-smi` is available.

```powershell
cargo build --offline -p rockport-runtime --example graphics
$env:ROCKPORT_CAPTURE_HOUR = '15.5'
$env:ROCKPORT_CAPTURE_QUALITY = 'balanced'
& ./tools/graphics-benchmark.ps1 target/graphics-afternoon
```

Use `low`, `balanced` or `high` and a decimal hour in the 24-hour day. The harness waits for initial residency and saves a driving view plus a second camera for the paint and windows. Use `street-latency.txt` for synchronized frame latency. On adapters with timestamp queries, `street-gpu.txt` gives GPU timings around the complete draw. Benchmark mode resolves query pairs into aligned slots, then reads the buffer once after the interval. Pass `-Executable` to the script to measure a saved build with the same instrumentation. The interactive surface timer in `street-render.txt` does not run offscreen.

## Verification scope

- The workspace check covered all targets. Renderer, runtime and editor tests covered material classification, clock wrap and pause, sun orientation, invalid brake inputs, camera data, draw batching and simulation state. Installed-data tests checked original HUD resources, minimap registration and police initiation.
- The scripted drive ran through acceleration, brake, steer, handbrake, reverse and reset. The editor smoke test exercised cancellation, play, pause, 100 exact neutral steps, resume and stop with an unchanged document.
- Smoke tests exercise synthetic input. Manual slider interaction, sustained pursuit performance, other GPU backends and city-wide asset classification remain unverified.

```powershell
cargo check --workspace --all-targets --offline
cargo test --offline -p nfsmw-render -p rockport-runtime -p rockport-editor
cargo test --offline -p rockport-runtime --lib -- --ignored original_hud_resources minimap_registration installed_ambient_police_admission_and_initiation
cargo run --offline -p nfsmw-drive -- --rockport --no-audio --self-test --capture-dir target/graphics-drive
cargo run --offline -p rockport-editor -- --smoke-test target/graphics-editor
```
