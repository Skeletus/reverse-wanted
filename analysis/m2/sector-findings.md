# Rockport section 141: directory and scene placement

The first bounded M2 scene is original section **141**, with source names
`TRN_CT_Road_Colonial_01`, `TRN_CT_Terrain_Colonial`, and
`TRN_CT_Props_Colonial`. A friendly map/neighborhood name and comparison against
the original game's rendered scene are not established by these names alone.

## Reproducible inspection

```powershell
python tools/probe_m2_sectors.py --game-root 'D:\NFS MW\Need for Speed Most Wanted 2005' --sector 141 --output analysis/m2/sector141.json
```

This reads the original files, writes only structural JSON, and copies no asset
payloads. The stream is memory-mapped read-only. SHA-256 identities:

- `TRACKS/L2RA.BUN`: `7973374e53aa079cd4a8ec4011dd9aa11c680ca1868311ca4f4216fbd97b008f`
- `TRACKS/STREAML2RA.BUN`: `0fb369d58b681568897188752bc47df5d93a193317996af377f13c7df5ad806b`

## Stream directory: confirmed structural observations

The `0x00034110` chunk at L2RA offset `0x38dd0` contains 66,240 bytes,
exactly 720 records of 92 bytes. The following interpretation is validated on
all 720 records against STREAML2RA's independently walked chunk boundaries:

| Record offset | Interpretation | Validation |
|---|---|---|
| `+0x08` | Disk section identifier, uint16 | 720 unique identifiers; native compares 16-bit values; includes section 141 |
| `+0x14` | Absolute stream offset | Every value is 2,048-aligned and starts a top-level chunk |
| `+0x18` | Stream byte span | Every end is a top-level chunk boundary and within the file |
| `+0x1c` | Second length field | Preserved in JSON; exact runtime role unconfirmed |
| `+0x20` | Metadata-length candidate | Preserved; no runtime behavior inferred |
| `+0x24` | Order candidate | Preserved; no loading priority claimed |

Section 141 is record 115 (zero-based), at directory byte `0x3b72c`.
Its stream range is **`[0x95d0800, 0x9603160)`**, 207,200 bytes. It contains
five solid-list containers, two scenery containers, one texture pack, nine
padding chunks, and four other chunks. The geometry and texture dependency
investigation is recorded separately in `mesh-sector141.json` and related files.

Shared section 2400 is stream `[0, 18707408)` and supplies global solids.
Shared section 2500 begins `0x11d8000` and spans 105,783,588 bytes, supplying
global texture packs. These are directory sections, not assumptions about
which resources the original streaming scheduler keeps resident.

## Scene records: confirmed structural observations

Scenery container `0x80034100` has these relevant children:

| Chunk | Interpretation | Record size |
|---|---|---|
| `0x34101` | Header aligned to 16 bytes; scene identifier at aligned `+0x0c` | observed payload 60 bytes |
| `0x34102` | Models: 24-byte name, four solid keys at `+0x18..+0x24` | 72 bytes |
| `0x34103` | Placements, starting at next absolute 16-byte boundary | 64 bytes |

Section 141 has 35 model records and 65 placements: four terrain/roadside
models with four instances in the first container, and 31 models with 61
instances in the second. Every placement's model index is in range. First
container starts at `0x95fe680`; second at `0x95fe9d0`.
The two scene header identifiers are **141 and 101** respectively: these must
not be filtered by equality to the disk section identifier. The relationship
between scene/visibility identifiers and streamed resource identifiers awaits
native confirmation.

Placement layout:

| Offset | Observed meaning |
|---|---|
| `+0x00` | World bounding-box minimum, three float32 |
| `+0x0c` | World bounding-box maximum, three float32 |
| `+0x18` | Flags, retained without invented bit meanings |
| `+0x20` | Translation, three float32 |
| `+0x2c` | 3x3 matrix, nine signed int16 values, scale `1/8192` |
| `+0x3e` | Model-table index, uint16 |

The first four placements have an identity matrix and zero translation;
their terrain meshes already contain world positions. Shared props use local
mesh positions plus per-instance transforms. Applying the stored matrix as a
**row-vector transform** gives world component `c`:

```text
world[c] = translation[c] + sum(local[k] * matrix[k*3+c] / 8192, k=0..2)
```

Independent bounds closure with original streetlight vertices matches stored
placement AABBs to approximately 0.000213 and 0.000122 units for two instances.
Transposing the second instance's matrix instead produces 4.8087 units of
error. This confirms orientation and scale for these sampled assets; it does
not establish all engine instance types or flag semantics. Detailed bounds
evidence is maintained by the mesh probe.
`transform-closure.json`, reproduced by `tools/validate_m2_meshes.py`, extends
the check to all 65 placements. Thirty-eight bounds agree within 0.001 units;
some authored bounds differ (for example shadow upper bounds expanded by two
units). This is not a claim that every stored AABB equals tight mesh bounds.

Eight of the 65 placement matrices have negative determinants; 32 have
`abs(abs(det)-1) > 0.001`, so scale cannot be discarded. The determinant range
is approximately -1.3065 to 4.9327. Rendering needs inverse-transpose normal
transforms and winding reversal for reflected instances when backface culling
is enabled. These are consequences of the recovered affine data.

The Rust implementation is `crates/nfsmw-formats/src/scenery.rs`:
`directory` validates section disk bounds, `parse` reads a bounded section,
and `Placement::transform_point` applies the affine transform. Two malformed
input tests plus the explicitly enabled original-sector test passed. The
original test checks 720 directory entries, 35 models, 65 placements, scene
identifiers 141/101, and a known original streetlight matrix. All-targets
Clippy with warnings denied also passed for the formats crate.

## Native evidence and coverage limits

REA/Ghidra decompilation of **`0x72bd60`** confirms the `0x34110` payload pointer,
record count `payload_length / 0x5c`, 92-byte stepping, and 16-bit section-ID
comparisons at record `+8`. It directly calls `0x727de0` on certain restored
records; the exact restoration policy is outside this reader's scope.
**`0x72bf00`** handles the corresponding unload and clears the directory pointer
and count after calling `0x728730`. Readable pseudocode and original call
relationships are in `pseudocode/` and `function-index.json`.

| Saved response | Function / observation | REA evidence ID |
|---|---|---|
| `rea/020-section-handler.json` | `0x72bd60` loader | `ev_3b8dfe3b09361e621e39bb75cda083841c2d84c61c8b5d0adb5c928794e7def6` |
| `rea/021-section-handler.json` | `0x72bf00` unload | `ev_d26782fb757dc6e042f62606a0bf1f2309a57dedb536ca33d918c08f9914a326` |
| `rea/026-scene-raw.json` | 1,024 raw bytes beginning `0x7311f0` | `ev_05cd2f7116e82257fefd6282879f5edd3188d3cec139c19484c5f4bb653769e9` |
| `rea/027-scene-raw.json` | References to `0x7311f0` | `ev_c01829b0b695c75cab4211b1c92c536f3c5200e87c9c2b0cb5ff3e4df03a3686` |

Ghidra did not recognize the scenery loader region as a procedure: exact entry
`0x7311f0` and multiple interior-address queries returned `not_in_procedure`.
No Ghidra pseudocode for that region is claimed. Instead,
`scene-loader-disassembly.txt` retains a bounded GNU objdump decoding of
`[0x7311f0, 0x7315f0)`. The same 1,024 bytes returned by REA match the original
file exactly (`scene-loader-byte-validation.json`). This code:

- At `0x731279..0x73127f`, aligns the header to 16 bytes and reads scene ID `+0x0c`.
- At `0x7312e1..0x7312fd`, handles `0x34102`, keeps the payload pointer, and divides
  its size by 72; the loop at `0x731353` advances `0x48` bytes.
- At `0x731363..0x731384`, handles `0x34103`, rounds its payload start to a
  16-byte boundary, subtracts that padding, and divides the remaining size by 64.
- At `0x731450..0x73150b`, iterates four model-key slots and calls `0x506af0` to
  initialize resolved model objects. The complete LOD policy is not established.

Reproduce the independent disassembly with:

```powershell
objdump -d --start-address=0x7311f0 --stop-address=0x7315f0 'D:\NFS MW\Need for Speed Most Wanted 2005\speed.exe'
```

The affine matrix's orientation and scale currently rest on original-asset
bounds closure, not a decompiled native matrix-expansion routine. The Rust
reader's bounds and finite-value checks are defensive implementation choices
rather than claimed original behavior.

The probe does not reconstruct streaming selection, LOD policy, collision,
visibility trees, or animated/destructible prop behavior. It does not count
structural success as validation against the original game's appearance.
