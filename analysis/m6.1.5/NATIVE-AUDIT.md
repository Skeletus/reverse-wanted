# M6.1.5 original world structure and native audit

Evidence scope: original files opened read-only; static native analysis and asset metadata, not original-game execution. The REA skill was applied. The current REA session reported `open: false`; the Ghidra connector reported no live instance. Existing matching M2/M6.1 exports were reused. A bounded Ghidra 12.1.4 `-noanalysis` export follows only explicit callees observed in the existing directory-loader evidence. No installation bytes were modified.

## Source identity and established structure

| Source | SHA-256 / observation |
|---|---|
| `speed.exe` | `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c` |
| `TRACKS/L2RA.BUN` | `7973374e53aa079cd4a8ec4011dd9aa11c680ca1868311ca4f4216fbd97b008f` |
| `TRACKS/STREAML2RA.BUN` | M2 identity `0fb369d58b681568897188752bc47df5d93a193317996af377f13c7df5ad806b`; 532,663,556 bytes |

The original `0x34110` directory in L2RA has 720 unique 92-byte records. Section identifiers at +8 are u16, stream offsets at +0x14 and sizes at +0x18 delimit bounded original chunk spans. They are resource identifiers, not a numeric district range. Shared sections 2400 and 2500 supply geometry and textures. Source: [M2 sector findings](../m2/sector-findings.md), [full retained directory](../m2/sector141.json).

The previous 174-section Rosewood allowlist was a host scope policy inferred from `TRN_CT_*` placements and landmark names. Its 30-unit horizontal AABB graph was explicitly spatial corroboration, **not** a recovered original road graph. Seven mixed sections were excluded because their CT contribution lacked CT roads. These are scope restrictions that full-map discovery may supersede; they are not malformed-resource guards. Preserve chunk-boundary checks, finite-value checks, supported vertex/texture formats, index checks and distinct collision decoding. Source: [M4 region findings](../m4/region-findings.md), `tools/probe_m4_region.py`.

Scene IDs cannot be equated with disk IDs: disk section 141 contains visual scene IDs 141 and 101. A single section can include CT/TC/CP assets and companion/LOD resources. `CT`, `TC`, `CP` are observed authoring labels; their exact correspondence to named districts has not been recovered as a native enumeration. Rosewood association has prior user/landmark corroboration; assigning every section to Camden Beach or Downtown Rockport from its prefix alone would overstate the evidence.

## Reused native evidence

| Address / source | Established observation | Boundary |
|---|---|---|
| 72bd60, M2 `ev_3b8dfe3b09361e621e39bb75cda083841c2d84c61c8b5d0adb5c928794e7def6` | Directory registration, 92-byte records, u16 section comparisons | Does not establish visibility or district adjacency |
| 72bf00, M2 `ev_d26782fb757dc6e042f62606a0bf1f2309a57dedb536ca33d918c08f9914a326` | Directory unload clears pointer/count after 728730 | Not the complete residency policy |
| 72c070, M2 `ev_31b5f1e0a847421e926bb78499bf29172eedd6ea2849b8ad07a00e4367522f1b` | Normalizes identifiers through 724360, adjusts some modulo-100 IDs, links resource lists at record +58 | A disk ID is not necessarily its runtime resource identity |
| 7311f0..7315f0, M2 bounded disassembly and REA byte validation | Aligned scene header, 72-byte model and 64-byte placement records | No complete LOD/visibility policy |
| 76ceb0 / 783b80, M6.1 exports | CARP spatial cell loading and packed collision candidate references | Collision broadphase membership, not road-network connectivity |

## New bounded native exports

Run from repository root:

```powershell
python tools/run_m5_ghidra.py 0x724360 0x727de0 0x727c40 --output ../m6.1.5/native-streaming --project m615-native-audit
python tools/run_m5_ghidra.py 0x7242a0 --output ../m6.1.5/native-remap --project m615-native-remap
```

Exports retain target digest, complete decoded body ranges, pseudocode, assembly and direct references. Pseudocode types are provisional. These are direct Ghidra exports, not new REA evidence IDs; reusing a filename or earlier Evidence ID for these would misrepresent provenance.

- [724360](native-streaming/0x724360.txt) lazily initializes a 2,800-entry reverse mapping at 9ab6b8 by calling 7242a0 for each index. Entries with no mapped value return the original input. This proves an explicit identifier mapping layer; no new disk/scene equality rule is warranted.
- [7242a0](native-remap/0x7242a0.txt) is platform-dependent: it compares the supplied string against the literal at 8a87a4, returning the input on equality; otherwise it handles 24xx/25xx specially and consults one of two pair tables. A read-only PE-section mapping inspection found `PC` at 8a87a4 (file 4a87a4), `GAMECUBE` at 8b2a5c (file 4b2a5c), and integer **10** at 903164 (file 503164). Thus the 724360 call in 72c070 with the same PC literal does not itself explain the 141/101 resource distinction. The following modulo normalization subtracts 10 only for remainders 10..19. These observations must not become a guessed collision-to-disk ID conversion.
- [727de0](native-streaming/0x727de0.txt) increments a counter, passes record +4c/+54 through 658dd0 with flags 2087, then sets record +c=4 and +40=0. The callee/resource semantics are not fully recovered.
- [727c40](native-streaming/0x727c40.txt) clears selection/cache fields and a bitset. Its recovered body includes tail-shared ranges at 723940 and 723960. This is reset behavior, not a route-selection algorithm.

## Original collision spatial metadata

[probe-native-grid.py](probe-native-grid.py) reproduces [native-collision-grid.json](native-collision-grid.json) with no proprietary mesh payload extraction. It verifies the L2RA digest and uses the offsets already established in [M6.1 assets](../m6.1/ASSETS.md).

- Global `CGcn` has **2,779** stored cells; `CGrd` dimensions are **103 × 92**. Its retained first six floats are `[-4800, 0, -1664, 1, 64, 1/64]`. Native 764340 consumes +10 as cell size and +18/+1c as dimensions.
- Each variable cell advances `20 + 4*(byte8+byte9+bytea+byteb)`. Category zero starts at cell +20+u16(+c), with byte8 entries, as 783b80 shows.
- The report preserves all **21,112 category-zero references**, split into high-16-bit sector-table index and low-16-bit instance index. Native 783b80 bounds the former against 0xa8c, selects table 9b38a0, and strides instances by **0x40 bytes**. Earlier prose saying “40-byte instance” is hexadecimal shorthand and must not be read as decimal 40.
- Many referenced collision indices, including 101, are absent from the disk directory. The report lists every mismatch. Feeding these values directly into disk streaming would be wrong without resolving the native mapping and resource registrations.
- Co-occurrence in a cell is genuine original collision spatial metadata. It does **not** prove two roads connect, share elevation, or can be crossed by the BMW. Other cell categories and dynamic lists remain outside this bounded audit.

## Coordinate and contact contracts to preserve

Visual original coordinates are Z-up; viewer conversion remains `[x,y,z] -> [x,z,-y]`. Instance matrices use the M2 row-vector orientation with i16/8192 entries; terrain may already contain world positions. Original collision has a separate inverse-instance transform and converts native world to viewer with `[z,y,x]`. Reusing the visual transform for collision would corrupt positioning.

M6.1 strips use signed16 positions at 1/128 plus strip centers, retain original material keys, and suppress flagged triangles. Convex records remain unsupported and are not replacement road surfaces. Native CARP material keys resolve separately from visual textures. Sources: [M6.1 assets](../m6.1/ASSETS.md), [native ledger](../m6.1/NATIVE.md).

Preserve the completed contact ABI correction: retention consent passed to 789cc0 is literal true; prior compression controls cached-triangle reuse. Finite-support invalidation is the host adapter policy, not recovered native plane-retention lifetime. Source: [completion ABI audit](../m6.1/completion/native/CONTACT-LANDING-AUDIT.md). No tire, suspension, or rigid-body changes follow from this audit.

## Acceptance boundary

The directory inventory and original collision references are answered. Native district enumeration, visibility dependency lists, full ID mapping, road-network adjacency, bridge/tunnel semantic tags and exact original streaming scheduler remain partial or unresolved. A full directory scan, grounded representative traversals, return/revisit routes and GPU captures must establish host coverage separately. Neither original AABB proximity nor a collision cell shared by two sectors is sufficient evidence of a traversable district connection. No claim of complete Rockport accessibility follows from this native audit alone.
