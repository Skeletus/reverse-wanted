# Rockport sector 141 mesh and texture evidence

The supported M2 profile uses sector 141, `TRN_CT_*_COLONIAL_01_CHOP_A1`, from the original `TRACKS/STREAML2RA.BUN`. Source files are read-only. The global mesh section is bytes `0..18707408`; sector 141 is bytes `0x95d0800..0x9603160`. Full source digests are retained in `sector141.json`.

## Confirmed native layout and local asset checks

The existing mesh loader at **0x6e3ee0** (REA evidence `ev_066389a2c0bdd8068fc59f3cebe1297ddc48bea62d00554667bda30e74c9d765`) establishes 16-byte material/header/index alignment, 128-byte vertex alignment, 104-byte material records, and separate vertex streams. Its `0x134b01` case assigns each stream to consecutive materials until the material format ID at `+0x30` changes. Index values are local to the selected stream, and cumulative across consecutive materials using that stream. The shared index buffer is partitioned by record `+0x44` start and `+0x5c` count; `+0x40 * 3 == +0x5c` holds for every selected draw.

Declaration builder **0x6d5c10** (REA `ev_95279efcd445a34b4c746532124d66930a3e6904c706aca834ee3ed17fa49af3`) reads `0x8f9b60 + format * 0x90`, starting declaration pairs at `+4`, until type 8. Field byte sizes are mapped at `0x8fad7c`. Original PE bytes corroborate these profiles:

| Format IDs | Stride | Fields |
|---|---:|---|
| 0, 4, 5, 6 | 36 | FLOAT3 position +0, FLOAT3 normal +12, D3DCOLOR +24, FLOAT2 UV0 +28 |
| 1, 3 | 60 | preceding fields, FLOAT2 UV1 +36, FLOAT4 tangent +44 |

Format numbers express shader/declaration variants; identical memory layouts do not imply identical shaders. All extra components are retained. Four vertices in `XS_CP_STEAKHOUSE_1B_00` contain authored `0xffc00000` NaNs in tangent XYZ at source vertex offsets `0x6408a0`, `0x6408dc`, `0x640918`, `0x640954`. These unused base-renderer fields remain raw bits. Position, normal, and UV fields must be finite.

World packages contain direct `0x80134010` solids and a key index, but the sampled packages lack the BMW `0x134004` offset directory. Consequently the new Rust parser enumerates framed direct solids and retains absolute offsets rather than fabricating directory entries. The selected section has 12 solids / 27 materials. Its 23 referenced global solids also decode successfully, including building format 5 and tree format 6. The 16 global geometry packages contain 2,331 solids; unselected profiles are not claimed supported.

## Texture coverage

The global texture section at `0x11d8000`, length `105783588`, contains 19 plain TPK packages. Along with sector 141's own single TPK, the inventory has 1,819 descriptors: 1,082 DXT1, 710 DXT3, and 27 DXT5. The original plain descriptor/index/format/data profile from M1 is reused, with explicit absolute-file-base alignment for bounded package reads. All primary diffuse texture keys used by the selected solids resolve. Of 96 keys in their tables, 94 resolve in these packs; unresolved `70a13912` and `7e16a782` are auxiliary bindings, not the base diffuse bindings. Their semantics are not invented.

DXT5 is necessary for original `ORG_CT_TREELINE1`, `ORG_CT_TREELINE2`, and `ORG_CT_FALLTREETOP1`, keys `bf657865`, `bf657866`, `c874ac8f`. The portable decoder now supports both interpolated-alpha endpoint modes and unconditional four-color BC3 RGB. Alpha interpolation follows Microsoft's [Direct3D 9 texture alpha documentation](https://learn.microsoft.com/en-us/windows/win32/direct3d9/textures-with-alpha-channels), including integer rounding. No proprietary texture data is redistributed.

The renderer's base diffuse path does not reconstruct the original multi-layer world shader, normal/specular mapping, reflection, baked shadow composition, or animated foliage. UV1, tangent bits, all five texture slots and flags remain exposed for subsequent targeted work.

## Spatial transform validation

`tools/validate_m2_meshes.py` independently applies the scenery matrix to original mesh vertices. The row-vector equation is `world[c] = translation[c] + sum(local[k] * matrix_i16[k*3+c] / 8192)`.

The first two streetlights match stored placement bounds within 0.000213 and 0.000122 units. Transposing the second matrix causes a 4.8087-unit error. Across all 65 placements, 38 match within 0.001 units. The stored boxes are not universally tight: four SHD boxes extend the upper Z by exactly 2 units; some fences differ by about 0.238 units and terrain/road bounds by roughly 0.1 units. These discrepancies are preserved in `transform-closure.json`, not corrected by arbitrary offsets. Runtime original-game visual comparison remains a separate acceptance requirement.

## Reproducible checks

- `python tools/probe_m2_meshes.py GAME_ROOT analysis/m2/mesh-sector141.json --start 0x95d0800 --end 0x9603160`
- `python tools/validate_m2_meshes.py GAME_ROOT analysis/m2/transform-closure.json`
- Set `NFS_MW_ROOT`, then `cargo test -p nfsmw-formats --test world_assets -- --ignored`: validates all 35 selected solids and actual DXT5 tree pixels/absolute offsets.
- `cargo test -p nfsmw-formats` and `cargo clippy -p nfsmw-formats -- -D warnings` pass. The BC3 test independently exercises both endpoint orders, all eight alpha codes, and four-color RGB with ascending endpoints.

`world_mesh.rs`, `dxt.rs`, and `plain_tpk.rs` are independent Rust implementations. Python is used only for retained investigation and cross-checks, not runtime asset loading.
