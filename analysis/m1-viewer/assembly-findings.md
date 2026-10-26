# BMW assembly observations

This is a static, bounded analysis of the installed BMW `GEOMETRY.BIN`, not a
claim of equivalent original-game vehicle assembly. Reproduce the asset measurements:

```powershell
python tools\probe_bmw_assembly.py 'D:\NFS MW\Need for Speed Most Wanted 2005' analysis\m1-viewer\assembly-observations.json
```

Source SHA-256: `3952ffa27724d9b4f4885eae11004dd7bc2822a2c7d93d711d297baa482e048b`.
The JSON preserves names, source offsets, stored bounds, uninterpreted header
matrices and marker records for all 31 names ending `_A`.

## Coordinates and header matrices

Positions for the body, interior, windows and lights already occupy a coherent
vehicle coordinate system. Front headlights are at positive X; rear lights at
negative X; named left windows/lights occupy positive Y and right ones negative
Y; roof/window vertices have greater Z than bottom vertices. Thus **X forward,
Y left, Z up is strongly asset-supported** for this file.

The 16 floats at aligned solid-header `+0x40` must not be blindly applied as
placement transforms. BASE and some windows contain a near-permutation rotation
despite their stored points already overlapping the corresponding BODY/window
positions. RIGHT_HEADLIGHT's matrix flips Y although its coordinates already
occupy the right side. Their runtime purpose remains unresolved here. This is
an explicit limitation, not evidence that the original ignores these fields.

BODY_A spans approximately X `[-2.112, 2.430]`, Y `[-0.927, 0.927]`, Z
`[-0.006, 1.226]`. FRONT_TIRE_A is wheel-local: X `[-0.332,0.331]`, Y
`[0.001,0.228]`, Z `[-0.329,0.329]`. FRONT_BRAKE_A and REAR_BRAKE_A are also
local to a wheel. Tire origin is not the vehicle origin. Wheel anchors are not
provided by the BMW solid marker records below.

## Marker records

Tire material partitions give a directional check: TIRE_KIT00_BACK consists of
four vertices in a plane at Y `0.228374`, with normals +Y. The rim's front is near
Y `0.001494`; its vertex normals predominantly face -Y. Therefore the stored tire
faces outward toward -Y. Its local origin lies near the outer face, not halfway
through its width. The brake marker's positive-Y translation moves inward. The
other vehicle side requires a rotation or reflection determined by its placement
consumer; a translation alone cannot orient both sides correctly. Material bounds
and mean Y-normal values are preserved in the probe JSON.

Native loader `0x5070e0` aligns chunk `0x0013401a` to 16 bytes, stores its pointer
at solid-header `+0x80` and divides remaining bytes by `0x50` for the record count.
Evidence: `ev_d92de46ffed39f18a0d07dfba0062641e1f2c1b534e7aec77b9768f8ab5dd8c5`,
saved in `../m1/rea/007-solid-loader.json` and `../m1/pseudocode/0x5070e0.c`.

Empirical record content is a key at `+0`, 12 zero bytes, and 16 plausible matrix
floats at `+0x10`. Name hashes computed as unsigned wrapping `h=33*h+byte`, seed
`0xffffffff`, reproduce BMW solid keys and the following actual executable strings.
Native `0x460bf0` confirms that exact hash recurrence and seed; Evidence
`ev_b6850d1e4ac286b413cfab921dfa7fa495c74db1c6f0a194b982b2394cf5e18e`
in `rea/011-hash.json`.

| Solid | Key | Matching literal at original VA | Matrix translation |
|---|---|---|---|
| BASE_A | `0x9db90133` | LEFT_HEADLIGHT at `0x8b3fd8` | `(2.162224, 0.580757, 0.472609)` |
| BASE_A | `0xd09091c6` | RIGHT_HEADLIGHT at `0x8b3f30` | `(2.162224,-0.580760, 0.472609)` |
| BASE_A | `0x31a66786` | LEFT_BRAKELIGHT at `0x8b4000` | `(-1.930355,0.652317,0.645817)` |
| BASE_A | `0xbf700a79` | RIGHT_BRAKELIGHT at `0x8b3f58` | `(-1.930355,-0.652320,0.643576)` |
| FRONT_TIRE_A | `0xa4ccd4ac` | FRONT_BRAKE at `0x8b4054` | `(0,0.0460478,0)` |

`0x74df10` now confirms marker consumers read the translation at record
`+0x40/+0x44/+0x48` and a direction at `+0x30/+0x34/+0x38` for light/effect
records (Evidence `ev_041da9d4ef35e0230737fab83f18037763834551aa4b8de8292c3aaae993c6d9`).
`0x75f5d0` looks up FRONT_BRAKE (`0xa4ccd4ac`) and REAR_BRAKE (`0xb2e13a0d`),
falls back from absent rear marker to front, and copies record `+0x44` into
object offsets `+0x150` and `+0x154`. Thus the lateral brake offset and fallback
are native-confirmed. This does not yet prove full matrix multiplication order.
No wheel center
is found among BASE/BODY markers. `DUMMY_WHEEL%d` at executable VA `0x8b4bfc` was
traced to `0x747f10`, which merely builds DUMMY_SKIN/WHEEL/SPINNER keys for the
selected skin variant, not geometric wheel positions (Evidence
`ev_b54c15c64457550977763c2b745947fd12954bfdd41124982303597457790524`,
`rea/018-wheel.json`). Candidate hashes for DUMMY_WHEEL0–3 do not occur
in this geometry, GLOBALB.BUN or attributes.bin; this bounded negative search
does not imply wheel anchors are missing from the game.

## BMW wheel attributes identified

`0x75f5d0` hashes the car type's name through lowercase VLT hash wrapper
`0x4549b0`, selects class key `0xa5b543b7`, and obtains its attribute layout.
It reads four consecutive float4 records at layout offsets `0x10..0x4f`.
The fourth component is used as a size value; the complete runtime wheel pose
consumer is still being investigated. Source Evidence
`ev_50c8346ba9f234aa908fefd16502edb123e2ebb715194643681704420dfc4b92`.

`0x454a0a` explicitly initializes EAX to `0xabcdef00` before calling `0x4517c0`.
The latter's unsigned recurrence is implemented by the probe: `default` hashes
to `0xeec2271a`, `bmwm3gtr` to `0xcd88083f`, and the distinct `bmwm3gtre46` to
`0x4e085fb3`. Evidence:
`ev_7b8689e0ea5df972c2366a1bd8cbe6a3218fc32476c04242413788aa8c51830b` and
`ev_010b6a8de3acfc6d946563309bbbcfa4a92415b48728eaae8a0556f4dd61ffe2`.

The probe's `assembly-attributes.json` records the complete read-only chain:

1. `GLOBAL/attributes.bin` VPAK A starts at file `0x80`; B at `0x55c00`.
2. Unique BMW identity/class pair `cd88083f,a5b543b7` occurs at B `0x20fe8`
   (file `0x76be8`). Its pointer placeholder at record `+0x1c` is `effecadd`.
3. `NrtP` source sections must be tracked: low-16-bit type 2 changes the
   current source to the high-16-bit file index. Marker `0x10002` at file
   `0x89068` selects A/BIN; marker `0x00002` at `0x9a81c` selects B/VLT.
   This distinction matters: source offset `0x20bd4` appears once in each
   source section. Treating all entries as B pointers wrongly makes the
   BMWM3GTRE46 relocation ambiguous. A `NrtP` 12-byte tuple at file `0x9be0c`
   in the B section contains source B `0x21004`,
   flags `0x10003`, target A `0x3db90`.
4. The resulting layout is at file `0x3dc10`; four float4s begin at `0x3dc20`:

| Index | X | Y | Z | W |
|---|---:|---:|---:|---:|
| 0 | 1.615 | 0.88 | 0 | 0.33 |
| 1 | 1.615 | -0.88 | 0 | 0.33 |
| 2 | -1.12 | -0.89 | 0 | 0.33 |
| 3 | -1.12 | 0.89 | 0 | 0.33 |

These are the BMWM3GTR record, not the similar BMWM3GTRE46 (which has X 1.60/-1.13,
Y ±0.91). The relocation tuple meanings are empirically cross-validated with the
native layout access, not a full generic VLT reconstruction. Z=0 does **not**
establish that wheel meshes should be placed at body Z=0. The following bounded
investigation resolves the original frontend's static adjustment.

### Native frontend rest pose

Garage controller `0x7b9ea0` calls `0x7a96c0` with its frontend car node.
`0x7a96c0` obtains four wheel positions from `0x737ad0` and radii from `0x737b60`,
then copies the positions into four wheel matrices at node `+0x370` (stride
`0x40`). It also sets body world Z to `mean(radius)-mean(wheel_z)-0.025`; that
garage ground placement is separate from the car-local wheel position.

`0x737ad0` copies the layout float4 and then adds an indexed scalar field
`0x8d5beb72` to Z, with array index `wheel_index >> 1`. `0x737b60` returns the
layout float4 W component as radius. The scalar field is a **native-confirmed
frontend wheel-height adjustment**; its schema name and physics semantics are
not asserted here.

| Attribute record | Field file offset | Array file offset | Front/rear Z additions |
|---|---|---|---|
| bmwm3gtr | `0x76c28` | `0x3dd30` | `0.21, 0.21` |
| bmwm3gtre46 | `0x7687c` | `0x3cf9c` | `0.27, 0.27` |

The local override table is observed at record `+0x20 + 4*u32(+0x18)`, with
`u32(+0x0c)` 12-byte `(key,pointer,flags)` entries. The adjustment entry has key
`8d5beb72`, placeholder `effecadd`, flags `0x20002`. Follow its pointer slot
through the scoped NrtP B-to-A mapping. Both target arrays have u32 header
`0x20002`, u32 value `4`, then two float32 values at `+8`. Native array accessor
`0x453890` confirms the header as u16 count at `+2`, u16 stride at `+4`, and
flags at `+6`; the flags' `0x8000` bit adds 8 bytes to the normal data offset
of 8. Here count=2, stride=4 and flags=0, establishing the float element offsets
without a heuristic. Evidence `ev_ddffdef40d3e7b36cde9e11d753c0b02affda8cd41b2874d3370827ab5c94d15`
is saved in `056-vltarrayitem.json`. The probe preserves
both complete chains and computed frontend positions in `assembly-attributes.json`.

Evidence: `051-fenodepose.json` —
`ev_e10ac64da844bc9018e740ddacf66b788e0bd6195ceab5afc3a1aa5c252f46c8`;
`052-wheelposition-get.json` —
`ev_1c2b0d4b7d00130c0402f1b3e8be1b53be19b26b607ddebf6436b15322f5dfc3`;
`053-wheelradius-get.json` —
`ev_3b378f1c15f168fad39a81621df32193047da2e8de99e097acfefe1f18540607`.

This result supports an original-asset static viewer pose. It does not validate
driving suspension, deformation, steering or a complete physics simulation.

## Part selection boundaries

BASE_A and the six individual KIT00_WINDOW_A solids duplicate their complete
position geometry: BASE contains 354 triangles; the individual windows contain
11+11+114+55+55+108 = 354. All 354 triangles match as a multiset of three positions
rounded to **seven decimal places**, ignoring vertex order. This comparison is
reproduced by the probe and retained as `base_window_overlap` in its JSON.
The combined BASE WINDOW_FRONT_MASK has 200 vertices/triangles, matching the
individual front (58), rear-left (39), rear-right (39), rear (64) masks. A viewer
must select BASE or the six separate window solids, not draw both. This geometric
overlap does not establish identical material parameters, vertex normals or UVs.

There are 31 `_A` solids: 18 car/body/window/light/brake/tire/interior/BASE entries,
DRIVER, six DAMAGE0 and six decal placement entries (the complete
list is authoritative in the JSON). Selecting `_A` is a viewer policy supported
by their larger vertex counts than corresponding `_B`/`_C`/`_D` files; the native
LOD chooser was not traced here.

DAMAGE0 pieces all bind the material named DAMAGE0, using two common texture
keys `0x236bd9ce` and `0xadc991db`; their vertices are not exact duplicates of
BODY_A (even after rounding coordinates to four decimals). They must not be
described as replaced body panels or assumed necessary for undamaged appearance
solely from their names. Their activation requires native consumer evidence.
Decal meshes are auxiliary decal placement surfaces with DECAL1…8 materials;
adding them opaque would cover the underlying car. A minimal clean-car viewer
may explicitly exclude decal/damage passes, with this rendering scope documented.
