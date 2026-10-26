# Native world visibility and placement evidence

Target: installed `speed.exe`, SHA256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. Original assets were read only. REA reported no open session; bounded Ghidra 12.1.4 headless exports reused the repository runner, explicit function seeds and no default analysis. Each function export records provenance. This investigation establishes visibility metadata, not complete native renderer equivalence.

## Authored scene visibility replaces spatial guesses

`L2RA.BUN` container `0x80034150` at file `0x16dc0` contains the original polygon and scene-list tables. Native loader `731e70` registers these tables, selector `72ca00` selects one list, and consumer `731870` emits its registered scenery IDs. These are concrete authored relationships; broad scenery bounds are not an equivalent visibility test.

| Chunk | Header offset | Payload bytes | Decoded rows |
| --- | --- | --- | --- |
| 34151 | 16dc8 | 808 | Configuration, first u32 = 40 |
| 34152 | 170f8 | 52876 | 515 polygons |
| 34153 | 24b28 | 46904 | 435 visibility lists |

Polygon row: runtime links at +0/+4; signed16 ID +8; signed8 vertex count +a; float2 XY minimum +c, maximum +14, center +1c; float2 vertices +24. Stride is `36 + 8*count`. List row: runtime links +0/+4, resolved polygon pointer +8, signed16 polygon ID +c, byte +e, signed8 stride count +f, signed16 active scene count +10, signed16 scene IDs +12. Stride is `20 + 2*stride_count`. There is no further per-row alignment. Preserve +e and trailing words; their full semantics remain undecoded.

`probe-visibility.py` independently decodes all rows and checks exact chunk consumption and finite coordinates. `visibility-metadata.json` contains every polygon/list and original file offsets. Installed values are nonnegative within native signed ranges.

`72ca00` iterates the 435 registered **list rows**, follows each resolved polygon, tests XY AABB then `7244f0` ray-crossing parity. It does not select arbitrary polygons among all 515. Successful containment moves the selected list to the front: overlapping polygon selection is history-dependent. Keeping only the current region first approximates immediate persistence but does not reproduce the full native MRU order. The consumer derives the point from the camera/view. XY corresponds to viewer `[x, -z]`; selection does not use altitude.

If containment fails, `72ca00` calls `729b20`, accepts its distance output only when strictly below float `0.1` (VA 890cd4, PE-mapped file offset 490cd4), and searches for a list with the returned polygon ID. If no list exists, `731870` falls back to registered scenes with `scene_id % 100 < 10`. When a list exists it also includes registered scenery IDs 2600..2699, then each nonnegative listed scene with an existing registry entry and non-null scenery pointer. Additional debug/view callbacks exist; this is not a complete emulation of those modes.

`729b20` searches only the primary polygon registry: ID quotient 1..20 and remainder 1..39 under runtime configuration 40. It first accepts containment and moves that polygon to the front; otherwise it minimizes `7247e0` distance, with equal distances choosing smaller signed16 polygon ID. `7247e0` minimizes finite-edge distance through `460000`: Euclidean XY distance in linear world units, not squared distance. `45f9f0` AABB bounds are inclusive; `7244f0` uses lower-inclusive/upper-exclusive Y crossings and strict X-before-intersection parity. Exact floating-point boundary parity is still subject to x87 versus Rust arithmetic differences.

At original XY `(373,2468)`, polygons 101,197,198,1893 overlap, but only 101 has a visibility list. Its 36 IDs are:

`101,102,103,106,118,120,123,124,129,130,141,142,143,146,158,160,163,164,166,169,170,185,187,198,199,809,849,1012,1050,1052,2246,2251,2261,2262,2413,2513`.

Therefore PAN scenes 198/199 are authored visible here; 191/197/297 are not. A blanket PAN exclusion would also be wrong. Scene IDs must be resolved through parsed package scenery inventories, and visibility applied per scene, since one package can contain multiple scenes.

Configuration 34151 overwrites global 903164 with **40**. This supersedes the static-initializer-only interpretation in the earlier NATIVE-AUDIT: native `72c070` uses runtime 40 when normalizing IDs such as disk141 to scene101. Avoid assuming disk IDs equal scene IDs.

## Placements and model references

`7311f0` registers scenery by header scene ID through `7299e0`. Each 72-byte model record has four original keys at +18..24 and runtime pointers at +28..34. Loader ignores 0, be43edbb and 90f70174, reuses equal keys, and applies pointer fallback from slot2 to slot1 and slot0 to slot1 when absent. This does not alone recover full runtime LOD selection.

`6beeb0` expands the placement signed16 matrix, and `6bef90` writes its authored XYZ translation into the output matrix. `pan-trn-original-placement-samples.json` records representative original placements. PAN terrain in scene297 has authored Z translation 848.482177 and identity rotation; flattening it or removing its translation is unsupported. PAN sampled flags are commonly 8000, but TRN props also carry that bit. Neither names nor that bit justify a universal panorama filter. `6d7c40` has batching eligibility flags; it is not evidence of the complete panorama visibility pass.

## Exact barrier group references

`34108` at 490b0 contains 22,340 six-byte `(scene_id, placement_index, low_flags)` records. `34109` at 69c50 contains groups registered by `728c00`: key +8, u16 group ID +c, signed16 count +e, u16 record indices +14, stride `(23 + 2*count) & ~3`. `727460` resolves group record indices, and `728850` applies low flags to the indexed 64-byte placement while retaining its high16 bits.

`barrier-activation-records.json` records the exact neon-arrow placements independently attributed by driving validation:

| Placement | 34108 index | Low flags | Group | Group key |
| --- | --- | --- | --- | --- |
| scene807 placement86 | 3353 | 8070 | 287 | 2d9c14c8 |
| scene110 placement113 | 8656 | 8070 | 22 | 2d9c150d |

These are authored group-controlled placements, not unconditional road geometry. Full event/group activation timing and the precise meaning of every low flag remain unresolved. No new event behavior is implemented by this evidence work.

## Limits

Follow-up bounded rendering trace: `731b10` obtains up to128 scene IDs from `731870`, resolves registered scenery, and calls `729640`. That function traverses the scene's spatial tree, frustum-tests node bounds, and calls `729120` for placement indices. `729120` applies per-view placement masks, frustum checks and model-slot/LOD selection, then queues the selected model with the original transform. Its inspected path contains no placement-bit8000-specific depth-write override. This is absence within this bounded path, not proof that all downstream solid shaders use identical depth state. Files `visible-placement-dispatch/` and `placement-render-filter/` retain exact exports. Do not introduce a speculative panorama depth pass from names alone.

The visibility lists establish intended scene visibility, not collision connectivity or all required streaming lookahead. Resource caps and collision retention still require independent validation. Complete shader/LOD parity, panorama-specific rendering effects, and activation lifecycles are outside this bounded analysis. A change based on these tables must still be validated with rendered captures and driving, especially at overlapping regions and scene/package boundaries.
