# Inspecting Rockport environment art

Set `NFS_MW_ROOT` to the installed game and run these commands from the repository root. The model generator reads nine catalog bindings and writes original GLB files with embedded coating maps under `.rockport/environment/street`. The game installation stays read-only. The generator preserves custom bindings to other files.

```powershell
cargo run --offline -p rockport-assets --example environment_models
cargo run --offline -p rockport-assets --example environment_coverage -- target/rockport-environment analysis/remaster/coverage
```

Open [the coverage dashboard](../../../../analysis/remaster/coverage/index.html) or [the JSON summary](../../../../analysis/remaster/coverage/coverage.json). The optional second directory receives only these two files. The local output also contains two tab-separated ledgers.

- `draws.tsv` lists every submitted draw before batching. Each row includes its disk, scene, placement ordinal, stable catalog ID, resolved solid, draw ordinal, texture key and name, source dimensions, SHA-256 of the decoded first RGBA level before masking, alpha policy and renderer assignment. It gives the placement origin in world space and the indexed bounds in local Y-up metres. A missing image has a literal `missing` digest. Its fallback dimensions describe the placeholder.
- `exclusions.tsv` lists placements with no free-roam draw and the reason. The survey uses the same inventory and selection as driving. The separate global sky package stays outside spatial streaming.

The summary records what the remastered path selects for each source draw. Shared materials count at every use. The model, placement, image and draw counts answer different questions. Review the actual scene and its frame times before judging visual quality.

## Authoring a replacement

Choose the exact `catalog_id` and zero-based `draw` from the local ledger. Add a relative filename to the corresponding object in `.rockport/environment/models.json`. Restart the renderer after changes.

```json
{
  "version": 1,
  "models": {
    "<catalog_id from draws.tsv>": {
      "0": "street/streetside.glb"
    }
  }
}
```

Each GLB replaces a single opaque source draw. Keep the original pivot, local axes and dimensions. Provide three independent nodes called `LOD0`, `LOD1` and `LOD2` with all transformations baked. Each node contains one uncompressed indexed triangle primitive with the same material. Use float32 positions and normals. Optional UVs use `TEXCOORD_0`, optional float32 linear colors use `COLOR_0`, and an optional embedded PNG supplies base color. Indices can use unsigned 8-, 16- or 32-bit components. The renderer reads base color and its factor, uses its own opaque surface response, and preserves the original prop's motion and visibility.

The reader accepts up to 8 MiB per GLB, 65,536 vertices and 300,000 indices across all levels, one embedded PNG of up to 1024 × 1024 pixels per model, and a 64 MiB shared model cache. Keep triangle counts nonincreasing. Unreadable models or incompatible bounds retain their source draw. The bounds check allows 8 cm plus 5% of each axis span, capped at 33 cm in total on each side.

## Comparing the installed models

The gallery arranges all nine props on a neutral floor and uses the normal engine renderer. These are controlled inspection poses. The gallery does not represent a street in the actual map.

```powershell
cargo build --offline -p rockport-assets --example environment_models
$env:ROCKPORT_ENVIRONMENT = 'current'
./target/debug/examples/environment_models.exe --preview target/rockport-props
$env:ROCKPORT_ENVIRONMENT = 'remastered'
./target/debug/examples/environment_models.exe --preview target/rockport-props
$env:ROCKPORT_ENVIRONMENT = $null
```
