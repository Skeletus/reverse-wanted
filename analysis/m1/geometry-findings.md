# M1: targeted solid-loader investigation and Rust ingestion

**Outcome:** enough information is now established to decode the BMW's stored
format-4 vertex and index streams in independent Rust. This is an asset-reader
component, not the M1 viewer. No original-game execution or visual comparison
was performed in this pass; no game file was modified.

The prior texture and geometry findings alone were insufficient for a viewer:
they established framing and seven usable textures, but not vertex declarations,
alignment, index counts, draw partitions, transforms or part selection. This
pass addressed the first geometry blocker and retained the remaining gaps.

## Target and scope

* `speed.exe` SHA-256:
  `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
* `CARS/BMWM3GTR/GEOMETRY.BIN`, 1,644,608 bytes, SHA-256:
  `3952ffa27724d9b4f4885eae11004dd7bc2822a2c7d93d711d297baa482e048b`.
* REA 6.2.0 / Ghidra 12.1.4; ten new targeted function dossiers, not a whole
  executable decompilation. The previous matching snapshot was imported.
  REA's ephemeral Ghidra provider still required a fresh default auto-analysis
  before querying uncached functions; old function investigations were reused.
* Full replies are in [rea/](rea), readable code and function addresses in
  [pseudocode/](pseudocode) and [function-index.json](function-index.json).
  Pseudocode is decompiler output, not original source. In particular, inferred
  ECX parameters, stack aliases and GPU-lock destination variables are imperfect.
  The dossiers preserve assembly and references for checking those artifacts.

## Native call relationships and structures

| Function | Directly observed behavior | Limit |
|---|---|---|
| `0x64a8b0` | Ignore ID 0; try handler from `0x45d650`; otherwise iterate 26 function pointers at `0x8f7dd8..0x8f7e40` | Registration route to solid package not resolved here |
| `0x501870` → `0x501760` | Directory initialization; expose pointer from package header `+0x78` and count from `+0x0c` | Generic resource relocation helpers not reimplemented |
| `0x501760` | `0x00134002` becomes package header; `0x00134003` payload assigned to header `+0x74`; `0x00134004` to `+0x78` | Does not alone prove every offset-directory field's meaning |
| `0x507680` → `0x5070e0` | Load a solid, optionally run relocation helpers, then finish registration | Full asynchronous scheduling remains outside M1 ingestion |
| `0x5070e0` → `0x6e3ee0` | Recognizes `0x80134010`; aligns solid header, installs child pointers, hands `0x80134100` to mesh loader | Part selection, transforms and LOD behavior not traced |
| `0x5070e0` → `0x5018f0` → `0x4fb210` | Solid key at aligned header `+0x10`; lookup uses index at package `+0x74`, count `+0x0c`, stride 8 | Hash generation algorithm not reconstructed |
| `0x6d6000` → `0x6d5c10` → previously analyzed `0x6c6080` | Allocate per-format objects, configure vertex declarations/stride and load effects | Full shader execution and material settings untraced |

The key directory's second word is a runtime pointer slot populated during
registration. It is zero on disk in the sampled geometry. The original loader
mutates an in-memory asset image; the Rust reader instead returns borrowed
regions and decoded values without modifying input bytes.

`0x5070e0` aligns the `0x00134011` payload to 16 bytes before reading the header.
It assigns `0x00134012` to header `+0x2c`, `0x00134013` to `+0x3c`, and handles
additional children `0x00134017/18/19/1a/1b`. For `0x0013401a`, it aligns to 16
and divides the remaining payload length by `0x50`. These extra records are
not yet assigned vehicle attachment/transform semantics in the implementation.

## Solid directory: observed file profile

The BMW file has one package, 97 solid children and 1,272 chunks including
padding. The `0x00134003` index has 97 eight-byte entries; `0x00134004` has 97
24-byte entries. All 97 offset entries point to exact `0x80134010` children,
and all directory/index/aligned-header keys agree.

| Offset within 24-byte record | Observation |
|---|---|
| `+0x00` | Key matching the key index and aligned solid header `+0x10` |
| `+0x04` | Absolute file offset of the matching solid chunk |
| `+0x08`, `+0x0c` | Equal lengths in this file; equal to the full chunk size including eight-byte framing |
| `+0x10`, `+0x14` | Zero in all 97 records; meaning retained as unknown |

The 24-byte layout and absolute-file-offset interpretation are **empirically
cross-validated** on this file; the native loader confirms the directory's
role, but its on-demand 24-byte-entry consumer was not traced. Compressed
solid variants are not supported. Stored names begin at aligned header `+0xa0`
and terminate within the header payload in all 97 records; this name location
is also empirical. Suffixes and damage labels are reported literally, without
claiming which combination forms the stock car.

The Rust `geometry` module rejects mismatched/duplicate keys, duplicate target
regions, offsets into arbitrary file data, unequal lengths and unindexed solid
children. It exposes raw headers and mesh byte regions for further work.

## Mesh loading: native-confirmed layout

`0x6e3ee0` establishes these rules (alignment is from the absolute loaded
address; file-offset alignment reproduces the sampled aligned asset image):

| Chunk | Native interpretation |
|---|---|
| `0x00134900` | Header at `align_up(chunk + 8, 16)`; material-record count at `+0x10`, index count at `+0x2c` |
| `0x00134b02` | Records at `align_up(chunk + 8, 16)`, stride `0x68` (104) bytes; format ID at record `+0x30`; runtime descriptor pointer installed at `+0x34` |
| `0x00134b03` | Data at `align_up(chunk + 8, 16)`; copy `index_count * 2` bytes; GPU format constant `0x65` |
| `0x00134b01` | Data at `align_up(chunk + 8, 128)` through chunk end; vertex count computed using descriptor stride at `+8` |
| `0x00134c02` | Name pointer installed at material-record `+0x60`, followed by name/hash resolution | 

The loader groups consecutive records with the same format ID to share a
vertex buffer. Its general multiple-format/multiple-stream path is not
implemented. The BMW sample has exactly one vertex stream per solid and all
238 material records use format ID **4**.

The runtime pointer array at `0x93de78` is zero in the static image. This was
not treated as a missing format. Xrefs led to initializer `0x6d6000` and
declaration builder `0x6d5c10`. The latter reads a 0x90-byte definition from
`0x8f9b60 + format_id * 0x90`, uses mapping tables at `0x8fad28`, `0x8fad48`,
`0x8fad70`, `0x8fad7c`, and stores the accumulated stride in descriptor `+8`.

For format 4, the definition at `0x8f9da0` contains type/usage pairs
`(2,0), (2,1), (4,2), (1,3)`, then type sentinel 8. Applying the code's mappings
gives the following **native-derived**, rather than visually guessed, layout:

| Vertex byte offset | Size | D3D declaration | Meaning |
|---|---|---|---|
| `0x00` | 12 | FLOAT3 / POSITION0 | Three little-endian floats |
| `0x0c` | 12 | FLOAT3 / NORMAL0 | Three little-endian floats |
| `0x18` | 4 | D3DCOLOR / COLOR0 | Packed ARGB word |
| `0x1c` | 8 | FLOAT2 / TEXCOORD0 | Two little-endian floats |

Stride: **36 bytes**. D3D numeric enum names were checked against the locally
installed Windows SDK `10.0.26100.0/shared/d3d9types.h` (usage around line 712,
types around 749, `D3DFMT_INDEX16 = 101` at 1444). Its path/hash and the raw
native mapping are retained in [mesh-layout-validation.json](mesh-layout-validation.json).
The SDK is a reference only, not a build dependency.

## Validation and implementation

The Rust `mesh::decode_format4` returns position, normal, packed color, UV,
u16 index data, raw material records and unused index-tail bytes. It does not
invent draw topology, base-vertex policy, texture bindings or part transforms.
Other format IDs and multiple streams fail explicitly.

Both the independent Python cross-check and Rust ingestion validated:

* **97** mesh records, **31,691** stored vertices and **75,636** indices.
* **238** material records; every aligned record span matches count × 104.
* Every vertex stream size is divisible by 36; position/normal/UV values are finite.
* Every declared index is within its solid's decoded vertex stream.
* 57 index chunks have no tail; 40 have two unused bytes beyond the declared
  index count. The native code copies only the declared count; tails are retained.
* Example `BMWM3GTR_BASE_A`: key `0x56ef602c`, solid at `0xd00`, 16,452 bytes,
  345 vertices, 1,062 indices and seven material records.

These totals include alternative LOD/damage/decal parts; they are **not** a
stock-car draw list. In-range indices do not establish correct triangle
partitioning, winding, orientation or vehicle assembly.

Rust validation: nine synthetic unit tests plus four opt-in installed-asset
tests passed, including corrupted copies in memory (bad ranges/keys, unsupported
format, oversized index count, NaN vertex and out-of-range index). Original
JDLZ/plaintext comparisons and seven decoded textures also pass. See
[../../RUST.md](../../RUST.md) for commands and scope.

Reproduce native-table/asset measurements without another Ghidra run:

```powershell
python tools\probe_m1_geometry.py 'D:\NFS MW\Need for Speed Most Wanted 2005' analysis\m1\geometry-observations.json
python tools\validate_m1_layout.py 'D:\NFS MW\Need for Speed Most Wanted 2005' analysis\m1\mesh-layout-validation.json
```

## Remaining blockers and next bounded investigation

1. **Draw ranges and material/texture binding:** trace the consumers of the
   104-byte records. Establish primitive topology, index ranges/base vertices,
   per-material texture slot resolution, transparency and culling. This is the
   next immediate blocker after the implemented vertex reader.
2. **Part selection and transforms:** recover stock part/LOD selection and
   coordinate/attachment transforms; raw matrices are preserved but not applied.
3. **Three HUFF textures:** still unsupported. No claim that the seven decoded
   textures cover every material dependency.
4. **Window/GPU/camera:** no renderer or interactive camera yet. Add them only
   with explicit handling of the unresolved assembly/material assumptions.
5. **Original comparison:** no viewer screenshot or behavioral equivalence test
   exists yet. M1 is incomplete; M2–M4 remain untouched in this pass.

A raw-byte candidate at `0x5075a6` did not resolve to an analyzed procedure.
That negative result applies only to that address; it is not evidence that
package loading is absent. `0x6c5d20` proved to be format-table cleanup, not the
initializer; the useful initialization evidence is `0x6d6000`/`0x6d5c10`.

## Evidence IDs

| Saved response | REA Evidence ID |
|---|---|
| `002-chunk-handler.json` | `ev_64c190737c15a3680cad3b392295f2875288e03d522b0b5f0ab3fc1e8a0b73e0` |
| `007-solid-loader.json` | `ev_d92de46ffed39f18a0d07dfba0062641e1f2c1b534e7aec77b9768f8ab5dd8c5` |
| `008-mesh-loader.json` | `ev_066389a2c0bdd8068fc59f3cebe1297ddc48bea62d00554667bda30e74c9d765` |
| `009-directory-loader.json` | `ev_0453e20e70f1191de7c78b85191af77f684a8026f9831b5f41c109ea8717cf17` |
| `013-solid-lookup.json` | `ev_725deb7c6c5430e0facd97b570b3cb5aa018bdddcd0b795e175da5641a9dd261` |
| `016-directory-caller.json` | `ev_ec103be6a5ce0ad6fb568d7b9b2869f1400b7c64efd2e8c00602187889ec5f3f` |
| `017-solid-caller.json` | `ev_39b17190e36685a127ab1798e8d5e4b96e810d5506b0b22e0f08993f63caa2ad` |
| `019-format-init-function.json` | `ev_71cb939036e8b5117d3b2034dfe97049e6b5fbeed67fc047898c8126cdbcd6a0` |
| `020-format-config.json` | `ev_95279efcd445a34b4c746532124d66930a3e6904c706aca834ee3ed17fa49af3` |
| `022-format4-declaration.json` | `ev_2802d0701277cf030c6a613e4e54cadbc7118313c6627c193cd6ad5440af8e4d` |
| `023-declaration-maps.json` | `ev_3c2da2c621f7bc80896f8ec5e765bcb193f11f7beb22645b7db6f72fd8853d50` |

The complete function index and REA replies retain the remaining resolving,
cross-reference, cleanup and negative-search Evidence IDs. Evidence exports and
the new snapshot are task-local; the native session was closed after export.
