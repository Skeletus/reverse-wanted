# M6.1 original collision assets

## Findings and evidence

Original installation was read-only throughout. Retained Ghidra exports identify speed.exe SHA256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. Existing M2 hashes identify L2RA.BUN and STREAML2RA.BUN. No visual mesh is reclassified as native collision.

The installed road collision resources are separate **CARP databases**, not the visual `0x80134000` solids or `0x80034100` placements. The executable linkage is:

- `0x78a120`: accepts global `0x3b800`, aligns payload to16, calls789be0.
- `0x76ceb0`: reads CARP `CDat` group, `CGrd` grid and `CGcn` cell records; constructs grid at global9b38a8 using764340. This global is the same grid consumed by the recovered wheel query783d70. Export: `ghidra-assets-grid/0x76ceb0.txt`.
- `0x7639b0`: reads `ci\0\0` instance table and `co\0\0` auxiliary table. Instance stride64; u16 instance+1a selects `ca` model key. It resolves disk-relative payloads and writes runtime model pointer at instance+1c. Export: `ghidra-assets-model/0x7639b0.txt`.
- `0x763960`: material key table at model+10+u16(model+2)+u16(model+6), byte(model+9) entries. Resolves original keys with6e95e0 and marks initialized byte+8. Original files retain keys; parser must never interpret them as runtime pointers.
- `0x7632b0` and `0x763b40`: instance world-to-local transform uses first row at0, third row at20, translation at30; middle row is world up for flags byte+12&3==0, otherwise cross(third,first). Native response inverts the transform for world-space vertices.
- `0x762530`/`0x762640`: packed strip vertices use signed16 XYZ * **1/128** (original float905cf4 =0.0078125) + strip center. Each record is8 bytes. First record metadata is vertex count; second metadata is strip flags; later metadata bytes are material index and triangle flags. Native suppresses triangle flags bit8. Exports: `ghidra-decode/`.

## Global collision grid

L2RA.BUN chunk3b800 starts **0x7bae0**, payload551432 bytes. CARP header is at0x7baf0. CDat node0x7bb00; CGcn entry0x7bb30 has2779 records and relative payload offsetc0 ->0x7bbf0. CGrd entry0x7bb40 has relative offset33890 ->0xaf3d0. These tags are unique in L2RA and absent from STREAML2RA.

Native76ceb0 places cells by u16(cell+4), advances20+4*(byte8+byte9+bytea+byteb), and retains resource identifiers. This establishes a distinct spatial acceleration structure. Current Rust integration may build its own bounded spatial grid from decoded triangles; that is an adapter, not a reconstructed native traversal/streaming scheduler.

## Sector141 collision database

Disk section141 retains the existing range `[0x95d0800,0x9603160)`. Its3b801 wrapper starts0x9601440, total7456 bytes, CARP at0x9601460. `Arti` group contains ca0..ca9 and ten ci instances at0x9602e30. This is separate from the141/101 visual scene placements. Never equate disk-section IDs with scene-resource IDs.

Model header16 bytes: u16 strip count+0, strip-region bytes+2, other/convex record count+4, other-region bytes+6; initialization byte+8, material count byte+9, retained material byte-size+0a, model id+0c. Strip descriptors16 bytes starting+10 contain center float3, radius u16+0c, vertex-block offset u16+0e (relative model+10). Radius scaling is1/16 in native query76c9b0. Vertex-block count u16+6 and flags u16+0e belong to the first two **vertex** records, not the descriptor.

Model3:13 strips,832 strip bytes, two material keys `6ca26f9b`, `19db2f1e`. Descriptor0 center[2.9375,-0.4765625,7.0625], vertex offset208, ten vertices, strip flags1. Instance3 translation[2450.5,-165.5,-372.75] in world-to-local space; inverted identity instance produces native world near[-2450.5,165.5,372.75]. Viewer conversion is `[native.z,native.y,native.x]`, matching established Rockport positions near[372.75,165.5,-2450.5]. Render-world original XY/Z-up conversion must not be reused on this already physics-oriented data.

`nfsmw-formats::collision::parse_sector` is a checked parser for these original strip resources. It emits native world triangle positions, original material keys, triangle/strip/instance flags and model provenance. It reports unsupported convex records explicitly; it does not fabricate triangle surfaces for them. Sector141 produces330 strip triangles,10 instances,45 unsupported convex records. This is not a claim that all curbs, walls or obstacles are strips.

## Additional resource investigated, not substituted

Chunk34159 at STREAM0x9600a70 contains a separate quantized triangle resource: aligned header+8 resource id, +c triangle count, +18 signed16 SoA triangles18 bytes each. X/Y quantum1/4 and Z1/16. Native74b110/74b3a0 register it;74b180 performs point-in-triangle search;754290 caches and samples it. Direct wheel-query linkage has **not** been established. It is not used as a replacement wheel collision mesh.

Chunk80036000 at0x9600540 has children36001/2/3, loader72b130 and unload72b220. Sector-scoped registration is proven; physics wheel triangle semantics are not. Export `ghidra-assets/` retains the bounded evidence.

## Limits

Convex records, collision primitive response, dynamic props, exact broadphase filtering, overlapping-resource precedence and native sector persistence remain unresolved. Existing174-section Rosewood allowlist and directory spans remain authoritative host scope. Geometry parser tests establish structural decoding, not original-game handling parity. Exact original runtime telemetry and matched gameplay remain necessary.

## Validation performed

`cargo test -p nfsmw-formats collision -- --include-ignored --nocapture`:4 tests passed, including read-only original section141 and all174 retained Rosewood sectors. Inventory:107198 decoded strip triangles,137 sectors containing collision instances,17539 unsupported convex records,zero parsing failures. `cargo clippy -p nfsmw-formats --all-targets -- -D warnings`:passed. The count of unsupported convex records is material: this decoder does not establish complete world obstacle collision.
