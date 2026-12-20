# Rockport in autumn · Trunks and building surfaces

[Open the 12-view comparison](index.html) · [Free Roam](../../../Run%20Rockport%20Free%20Roam.cmd) · [Material studies](../../../tools/environment-cook/art/surfaces.md)

Start with **College tree base** and **Maple roots** to see how the wood meets the ground. **Upper windows** and **Industrial waterfront** show how the cladding responds to afternoon light. Drag the divider or use the arrow keys to compare the same cameras in the [previous build](../botany/README.md) and this build. The gallery uses direct 1920 × 1080 renderer captures. [Previous metadata](previous.json) and [updated metadata](updated.json) include camera coordinates and file hashes.

## What changed

- **Wood** — The renderer fits tapered, fluted shafts to the original tree positions and sockets. It smooths and subdivides irregular forks, joins the surface normals at split collars and adds uneven root buttresses to suitable stationary trunks. The bark follows the wood grain along the shaft. Large split maples and birches use a continuous projection over the lower trunk. Moisture, shaded crevices and patchy moss vary with the bark surface and distance from the root plane.
- **Architecture** — Fitted edge profiles, masonry courses, sheet-metal ribs, trim and door jambs follow the existing wall planes. The original paint, signs, window masks and shop graphics anchor the buildings in 2005. Fine grain, chipped paint, aggregate and oxidation fade out between 16 and 76 metres. Glass receives a lighter runoff and roughness treatment.
- **Materials** — Four bark and four wall finishes extend the previous 24 layers. The [cooker](../../../tools/environment-cook/src/surfaces.rs) turns eight approximately 627-pixel synthetic source patches into seamless 2048 × 2048 tiles with additional procedural detail, mip levels, normals, occlusion, roughness and estimated relief. These are authored approximations. The compressed shared material arrays grow by 128 MiB to about 512 MiB, accounted for separately from the streaming budget. See the [installed layer manifest](evidence/materials.json).

## Citywide coverage

The [sector audit](evidence/geometry.tsv) loaded all 605 sectors. In 542 of them the importer found at least one eligible draw. A draw is one material section of an imported mesh. A single tree or building can contribute several. The [draw ledger](evidence/draws.tsv) tracks source, previous and updated geometry separately. The [exceptions file](evidence/remaining.tsv) contains only its header.

| Imported group | Eligible draws | Placements | New geometry this pass | Updated triangles |
| --- | ---: | ---: | ---: | ---: |
| Trunks and woody forks | 7,775 | 7,656 | 7,775 | 10,679,128 |
| Building surfaces (XB) | 14,060 | 3,678 | 7,028 | 8,518,829 |
| Masonry walls (XW) | 1,584 | 1,295 | 1,584 | 739,900 |
| Wall sections in scenery (TRN) | 1,356 | 1,119 | 1,356 | 517,321 |
| **Total** | **24,775** | **13,748** | **17,743** | **20,455,178** |

All 17,000 eligible architectural draws receive a finish. Of these, 7,032 keep the fitted geometry from earlier passes while 9,968 gain new geometry. The largest increase in vertex and index payload in any one sector was 3.43 MiB. The table sums across the entire map. Only nearby sectors are resident at once.

These counts describe the [wood](../../../crates/nfsmw-render/src/trunks.rs) and [architecture](../../../crates/nfsmw-render/src/surfaces.rs) selection rules. They exclude separate sign and grass draws, roads, bridge and tunnel structures, and the previously converted distant tree lines. Fitted detail preserves painted walls and the original structural surfaces underneath. It can repeat on long facades and leaves some old low-resolution artwork visible up close. The shader assigns four families of bark across 15 original wood atlases. The treatment is shared across similar trees. The distant canopy still uses the earlier levels of detail.

The renderer retains the same source poses and draw identities, including 443 movable wood draws and 53 movable building draws. Movable trees omit the new projecting buttresses. The environment changes leave the simulation, collision, vehicles, driving effects and road layout alone.

## Driving and performance

The [scripted Free Roam replay](evidence/replay.csv) matched all 1,560 previous simulation samples and seven vehicle records. SHA-256 hashes compare each UTF-8 file after skipping the telemetry header, stripping streaming counters and joining lines with LF. There were zero streaming errors. At all [nine stops and revisits](evidence/streaming.csv), the expected sector was resident with zero pending uploads. The highest streamed payload in this check was 279.42 MiB against the 512 MiB sector budget. These checks cover the sampled route and poses. They do not exercise every breakable object or inspect every placement visually.

The [moving approach](evidence/drive.csv) reproduced all 240 speed and camera samples from the previous pass and reached 150.903 km/h. The 95th percentile frame time was 12.536 ms. Five frames exceeded 16.67 ms and the slowest was 33.291 ms. The [previous test](../botany/evidence/drive.csv) had four frames over budget and a 34.68 ms maximum.

### 1080p Balanced on an RTX 5060 Laptop GPU

Each [stationary measurement](evidence/benchmarks.csv) covers six seconds after 40 warm-up frames in the optimized offscreen renderer. The measurements include submission and GPU completion and exclude startup and presentation. Memory is the peak dedicated allocation sampled for the renderer process. Previous results come from the [prior measurements](../botany/evidence/benchmarks.csv).

| View | Previous fps | Updated fps | 95th percentile | Peak dedicated memory |
| --- | ---: | ---: | ---: | ---: |
| College intersection | 99.83 | 100.42 | 11.457 ms | 1,418 MiB |
| Wet sunset | 89.79 | 86.21 | 13.431 ms | 1,424 MiB |
| Highlands | 88.11 | 88.43 | 13.392 ms | 1,360 MiB |
| College tree base | — | 122.51 | 9.530 ms | 1,424 MiB |
| Maple forks | 93.07 | 86.93 | 13.334 ms | 1,360 MiB |
| Industrial waterfront | — | 99.33 | 11.731 ms | 1,360 MiB |

The largest measured slowdown on a shared camera was at the maple forks. The tree base and industrial waterfront have no matching earlier timings. The performance samples come from this machine and this route.

![Free Roam at the College intersection](driving.png)

The renderer, asset, runtime and world library suites passed 401 tests with 140 ignored. Three material cooker tests passed separately. The workspace check completed with ten existing editor warnings. The renderer also ran the updated shader in Free Roam and during the gallery and benchmark captures.

## Run and verify

This workspace already has the pack installed. Start [Rockport Free Roam](../../../Run%20Rockport%20Free%20Roam.cmd) with **Graphics → Environment → Auto** or **Remastered** and restart after changing the mode. The [graphics guide](../../../docs/rockport-engine/GRAPHICS.md) covers the fallback settings. The original game installation supplies source assets and stays untouched.

To install elsewhere, run `./tools/install-environment.ps1` in PowerShell 7 from the workspace root. With the previous 24-layer pack in place, `./tools/install-environment.ps1 -SurfacesOnly` builds just the eight additional layers. The local pack is generated under `.rockport/environment`. The new geometry can load with the earlier materials if the optional extension is missing.

With `NFS_MW_ROOT` pointing to your supplied installation, reproduce the audit, comparison and tests with the following commands.

```powershell
./tools/install-environment.ps1 -VerifyOnly
cargo build --offline --release -p rockport-runtime -p nfsmw-drive -p rockport-assets --bin nfsmw-drive --example graphics --example environment_surfaces
./target/release/examples/environment_surfaces.exe target/surface-audit
./tools/remaster-surfaces.ps1 -Mode updated
cargo test --offline -p nfsmw-render -p rockport-assets -p rockport-runtime -p rockport-world --lib
cargo test --locked --offline --release --manifest-path tools/environment-cook/Cargo.toml
cargo check --offline --workspace --all-targets
```

The [gallery script](../../../tools/remaster-surfaces.ps1) uses the published previous frames and checks the camera, lighting, adapter, resolution, sector and image hashes. Keep the sibling `botany` directory alongside this gallery. Four earlier frames are linked from there. Recapturing the baseline requires the previous graphics binary and material library. The published comparison works offline.
