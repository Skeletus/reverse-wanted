# Rockport in autumn

The industrial ground pass restores the worn yard and track bed across 93 sectors. Compare [seven rail-yard views](industrial-ground/index.html) or read the [source findings, driving checks and GPU measurements](industrial-ground/README.md).

**The current build rebuilds the original trunks and adds fitted surface detail to buildings across Rockport.** Compare [twelve matched views](surfaces/index.html) and see the [coverage, materials and driving checks](surfaces/README.md). If you have the previous material library, run `./tools/install-environment.ps1 -SurfacesOnly` to add the eight new layers.

The fourth pass added individual leaves, branches and needles at close range and finished the last 100 building-tagged placements. Compare [ten matched views](botany/index.html), inspect the [100 rebuilt placements](botany/evidence/rebuilt.tsv) or read the [coverage and performance report](botany/README.md).

The [shell comparison](shells/index.html) and [shell and tree-line report](shells/README.md) document the third pass. Its list of remaining placements was the starting point for the fourth pass.

The earlier [eight district views](districts/index.html) and [material samples](districts/README.md) document the second pass. The comparison and measurements below cover the first pass.

## First environment pass

Open the [before and after gallery](gallery/index.html) to move the divider across nine matched 1080p views. Start with **Brick and glass**, **Lane markings** and **Highlands**. The images come straight from the engine. The comparison uses the previous Rockport renderer as its baseline.

[Citywide asset inventory](coverage/index.html) · [Rebuilt street props](models/README.md) · [Geometry and streaming](geometry/README.md) · [Driving regression](physics/README.md)

![College rooftops and tree lines in the current remaster](shells/updated/roofs.png)

## Start driving

Launch [Rockport Free Roam](../../Run%20Rockport%20Free%20Roam.cmd) from the workspace. When the pack is installed the launcher uses an optimized build. The [editor](../../Run%20Rockport%20Editor.cmd) and Free Roam share the **Graphics → Environment** setting. Restart after changing it.

| Setting | Next launch |
| --- | --- |
| Auto | Load the remaster if the local pack has passed verification. Otherwise use Current. |
| Current | Use the previous materials and scenery. |
| Remastered | Enable new scenery and shaders. Use available local maps and models with fallbacks. |

The command line accepts `--environment auto`, `--environment current` or `--environment remastered`. These override `ROCKPORT_ENVIRONMENT`, which takes priority over the preference in `.rockport/environment-mode.txt`. Use the repository root as the working directory.

## What changed

- **Roads and sidewalks** retain the original lane and intersection layout, markings and patched areas. Two scales of scanned aggregate, wear, wetness and scattered autumn leaves add detail. The leaves are part of the surface shader.
- **Buildings and shops** retain their footprints and original window masks. The renderer builds projecting frames, trim and canopy edges on compatible facades. Storefront windows show recessed display shelves and lighting that shift with the viewpoint. These are visual interiors only.
- **Trees and terrain** retain the source species, cutouts and autumn colors. Separate branches and folded leaf clusters add depth to 6,473 tree draws. Rock, soil, bark, grass, gravel and shoreline transitions have dedicated treatments. Sky, distance haze, water ripples and foam respond to the scene.
- **Street fixtures** include nine new three-level models at 2,582 placements. Another 4,711 source draws receive architectural or fixture geometry. The renderer reconstructs edges on 1,018 directional sign panels at twice their source dimensions and retains the lettering and route artwork.
- **Gameplay** uses the original road and collision surfaces. The renderer adds details after the game resolves placements. Vehicle models, driving effects and the HUD stay on their existing paths.

The [survey](coverage/coverage.json) processed all **605 streamable sectors** and 64,922 submitted placements. It assigned a treatment to **131,754 of 133,415 source draws (98.76%)** before batching. Repeated uses count separately. The renderer combines shared maps, procedural shading, geometry and selective model replacements. Most building shells, many foliage cards and the original sign artwork remain in use.

The remaining 1,661 draws keep their original response. These include parked vehicles, glow and reflector sprites, spacer and utility surfaces, oil decals and three unresolved draws. Six source texture keys are unresolved across 50 draws, with 47 also receiving a material treatment. Those draws still lack their original diffuse images. They include campus shelter triangles, two tire shop panels, two light fixtures and part of the Fish Market ramp. The inventory preserves the missing keys for review.

## Install on another checkout

Use PowerShell 7 at the repository root with Cargo, the Windows build toolchain, curl and an original local installation. The first build needs network access for uncached dependencies and material archives. Close the editor and Free Roam before rebuilding.

```powershell
$env:NFS_MW_ROOT = 'C:\NFS MW 2005'
./tools/install-environment.ps1
./tools/install-environment.ps1 -VerifyOnly
```

The [installer](../../tools/install-environment.ps1) downloads the [14 base materials](../../tools/environment-library.json) to `target/environment-sources` and builds [ten additional layers](../../tools/environment-facades.json) locally. The default 2K build checks the [pinned archive digests](../../tools/environment-2k.sha256.json) before extraction. The [cooker](../../tools/environment-cook/src/main.rs) prepares linear-light color mips, renormalizes normals and packs occlusion, roughness and metalness. The [street model generator](../../crates/rockport-assets/examples/environment_models.rs) binds each model to an exact local catalog draw. It keeps custom bindings to other filenames.

The installed pack stays in the ignored `.rockport/environment` directory. No files in the game installation are replaced. A successful installation records the base source URLs, licenses, dimensions, layer order and hashes in `manifest.json`. The installer checks all twelve channel files, the model index and GLB headers before enabling Auto. `-VerifyOnly` checks the existing pack without changing the preference or rebuilding. To add the new materials to an existing first-pass pack, use `./tools/install-environment.ps1 -FacadesOnly`.

The source maps are [ambientCG materials under CC0](https://docs.ambientcg.com/license/). The 2K pack was tested locally. `-Size 1` and `-Size 4` select alternate source sizes without pinned archive hashes. To use the highest mip of a 4K pack, set `$env:ROCKPORT_ENVIRONMENT_SIZE = '4096'` before launch. These two alternate builds remain untested.

### Resource limits and fallbacks

The renderer loads one shared array per channel on startup. The 2K arrays occupy about 384 MiB combined with the extension, or 224 MiB with only the base pack, on devices with BC compression. Base color and packed surface data use BC7. Normals use BC5. Other devices use 512 px RGBA arrays. Invalid extension channels fall back to the base library. Invalid base channels disable the scanned layers. Missing or incompatible model files leave the corresponding source draw in place.

The 512 MiB sector budget is separate from fixed GPU resources. If a new sector would exceed the budget, the renderer can discard decorative meshes and reduce reconstructed sign resolution before retrying admission. Close geometry is culled beyond 95 m. Surface detail fades out by 155 m. The pack uses a shared resident library and sector streaming. It does not stream individual texture pages.

## Performance and reproduction

The release build ran on an RTX 5060 Laptop GPU at 1920 × 1080 with Balanced settings. Each stationary measurement covered six seconds after 40 warm-up frames.

| Scene | Current p95 | Remastered p95 | Remastered mean GPU time |
| --- | ---: | ---: | ---: |
| College intersection | 11.55 ms | 11.58 ms | 2.45 ms |
| Wet sunset | 11.57 ms | 12.29 ms | 3.05 ms |
| Highlands | 12.29 ms | 13.13 ms | 3.01 ms |

The 240-frame approach reached 150.9 km/h. Remastered averaged 7.12 ms per frame, with 95% of frames at or below 10.25 ms. The second frame took 37.69 ms. The other 239 frames stayed within the 16.67 ms target. The two runs finished five and six asynchronous uploads respectively, so the timing difference alone does not establish a speedup.

Peak sampled dedicated memory was 964.94 MiB for the remastered process. At College the settled streamed payload increased from 195.79 to 229.04 MiB. Initial readiness for that camera took 3.35 seconds with the remaster and 2.72 seconds with Current.

### Default launch checks

With no explicit environment setting, both the editor and the optimized driving application reported all 14 compressed 2K surfaces. The editor completed Play, Pause, 100 neutral steps, Resume and Stop. Its document stayed unchanged. The optimized Free Roam self-test matched the Current development build on 1,560 driving ticks and all seven vehicle snapshots after excluding asynchronous streaming counters. No streaming errors occurred. These checks used scripted inputs and excluded audio.

### Reproduce the comparison

See [paired frame measurements](gallery/benchmarks.csv), [driving measurements](gallery/driving.csv) and [capture checks](gallery/checks.json). The benchmark runs offscreen, so its measurements exclude window presentation. GPU memory is sampled for the renderer process during the timed interval. It excludes startup peaks. Streaming payload only counts the resident streamed assets.

Use PowerShell 7 with access to the Windows GPU performance counters and `NFS_MW_ROOT` set. The gallery script checks resolution, mode, pose, camera, resident sectors, settled uploads and all 240 paired driving samples. It publishes the comparison after both sets pass.

```powershell
cargo build --offline --release -p rockport-runtime --example graphics
./tools/remaster-gallery.ps1 -RawDir target/remaster-verified -Executable target/release/examples/graphics.exe -Mode both
cargo run --offline --release -p rockport-assets --example environment_coverage -- target/rockport-environment analysis/remaster/coverage
```

The [authoring guide](../../crates/rockport-assets/examples/environment_coverage/README.md) explains the full draw ledger and local GLB mapping format. The [streaming test](geometry/README.md) checks six locations plus three revisits. The [physics comparison](physics/README.md) checks matched ground contacts and scripted driving. The audit does not establish visual quality at every placement or guarantee a sustained frame rate across every transition.
