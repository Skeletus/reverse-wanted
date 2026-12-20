# Rockport geometry and streaming

The [sector audit](sectors.tsv) loaded all 605 streamable sectors and validated the renderer's generated vertices, normals, indices and texture sizes. **516 sectors** received at least one of the treatments below. Coverage overlaps. The [material survey](../coverage/index.html) also covers surfaces that keep their original geometry.

| Treatment | Sectors | Draws before batching | Added triangles |
| --- | ---: | ---: | ---: |
| Window frames, cornices, canopy trim, eaves, lamp bases and sign edges | 424 | 4,711 | 2,873,154 |
| Tapered branches | 400 | 6,473 | 2,007,584 |
| Folded foliage sprays | 400 | 6,473 | 752,844 |
| Replacement street models | 270 | 2,582 | Varies by level of detail |
| Reconstructed directional sign panels | 161 | 1,018 | 0 |

Counts include repeated placements. Each tree contributes one branch draw and one leaf draw. The three additive geometry groups span 509 sectors. They use at most **1.74 MiB in one sector** (941) for vertex and index data. This excludes textures, model replacements and driver overhead. The renderer batches the geometry by material and spatial tile and culls detail batches beyond 95 m.

The [facade pass](../../../crates/nfsmw-render/src/environment_geometry.rs) clips frames to the actual pane masks, preserves the existing sills, and only extrudes continuous fascia bands. The [tree pass](../../../crates/nfsmw-render/src/environment_geometry/crowns.rs) attaches forked limbs to trunk cross-sections and uses the source species' textures and wind. Packed tree groups, skyline cards, ambiguous openings and movable objects keep their existing presentation where a reliable fit is unavailable. Dense sectors can reach the per-sector or per-draw vertex cap.

## Streaming verification

All [six road checkpoints and three revisits](streaming.tsv) completed in one renderer with zero pending uploads and zero reserved bytes at capture. The largest settled streamed payload was **233.35 MiB** at sector 769. No admission failed under the 512 MiB streaming budget. Fixed GPU resources, including the separately loaded 223 MiB compressed material library, are outside that figure.

Sector 141 returned twice to 157,525 visible triangles. Its return visits retained one additional sector (197). Sector 930 returned to 112,102 visible triangles and the same payload. The run used an RTX 5060 Laptop GPU, Vulkan 621.47, Balanced quality, 1280 × 720 and a fixed 15:30 clock. The checkpoints teleport the car. They do not measure continuous driving, transient allocation peaks or every possible sector transition. The automated geometry checks do not assess every facade and tree visually.

## Reproduce

Use PowerShell 7 from the repository root with `NFS_MW_ROOT` set to the local installation and the material and model packs installed. Use a fresh directory for each capture run.

```powershell
cargo test --offline -p nfsmw-render --lib environment_geometry
cargo build --offline -p nfsmw-drive -p rockport-assets --bin nfsmw-drive --example environment_geometry
$env:ROCKPORT_ENVIRONMENT = 'remastered'
./target/debug/examples/environment_geometry.exe > target/remaster-geometry.tsv
$env:ROCKPORT_CAPTURE_HOUR = '15.5'
$env:ROCKPORT_CAPTURE_QUALITY = 'balanced'
./target/debug/nfsmw-drive.exe --environment remastered --no-audio --rockport-stream-captures target/remaster-streaming
```

The [audit example](../../../crates/rockport-assets/examples/environment_geometry.rs) emits one row per sector. The capture command writes each checkpoint's payload and pending counts to `*-streaming.txt`, visible geometry to `*-render.txt` and readiness time to `driving-streaming-telemetry.log`.
