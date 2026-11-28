# Format boundaries behind the six chunk-scanner failures

**The six reported failures are six applications of the wrong outer parser, not six unidentified formats or six missing prop datasets.** Fresh read-only inspection identifies three VPAK carriers and three MemoryFile keyed directories. Existing format-aware VPAK tools successfully parse every VPAK entry. Every MemoryFile member is accounted for by byte identity or a byte-identical prefix of another installed resource. This resolves container accounting; it does not establish all payload semantics, runtime precedence or original-game behavior.

The original generic scan diagnostics remain intact for provenance. `unsupported_chunk_parse_regions: 6` in the coverage reports means six generic-scanner rejection regions. It must not be presented as “six unsupported file formats.” Machine-readable evidence, source SHA-256 values, member keys, offsets, sizes and exact matches are in [FORMAT-BOUNDARIES.json](FORMAT-BOUNDARIES.json).

## Carrier-level findings

| Installed file | Generic scanner stops at | Actual framing and fresh result | Relevance to the prop milestone |
| --- | ---: | --- | --- |
| `GLOBAL/attributes.bin` | `0x11` | VPAK, one entry named `db`; existing directory and relocation parsers succeed. A=351,103 bytes, VLT=338,448 bytes, 7,380 relocation mappings. | Direct prop, rigid-body and effect dependency source. Already recovered separately; not an unsupported carrier. |
| `GLOBAL/FE_ATTRIB.bin` | `0x11` | VPAK, one entry named `frontend`; A=52,699 bytes, VLT=60,176 bytes, 1,042 relocation mappings. | Native startup explicitly requests `frontend`. No aligned `smackable` class word occurs in its VLT section. Frontend semantics are supported by native evidence, not just its filename. Not evidence of an additional ordinary-prop placement catalog. |
| `GLOBAL/gameplay.bin` | `0x1580` | VPAK with **272 entries**; names start at 5,504. Existing parser validates all 544 A/VLT spans without overlap. Every VLT section reaches its exact end through five chunks. | Contains race/challenge packs and `gpcore`. Event configuration or activation dependencies can still matter; full class/field semantics were not recovered here. No aligned `smackable` class word occurs in these VLT sections. |
| `GLOBAL/GlobalMemoryFile.bin` | `0x29` | Magic `0x53219999` at +8; 25 bounded directory members. 15 are entire byte-identical installed resources; 10 are byte-identical prefixes of identified installed resources. | Contains exact copies of attributes, compressed GlobalB and environmental audio metadata. Relevant as an alternate carrier, but no newly independent prop catalog was found. Loader precedence remains unresolved. |
| `GLOBAL/InGameMemoryFile.bin` | `0x29` | Same directory family; 25 bounded members, all byte-identical to installed resources. | Speech, NIS audio, audio FX/mix maps and the exact `TRACKS/PrecullerBooBooScript.hoo`. Audio and preculling may be shared dependencies; this is not an unparsed extra mesh-placement bundle. |
| `GLOBAL/PermanentMemoryFile.bin` | `0x2e` | Same directory family; 30 bounded members, all byte-identical to installed subtitle resources. | Subtitle payloads, including blacklist/tutorial/story entries. No independent prop-resource gap arises from this outer-parser failure. |

The raw `0xce70d7db` word search is bounded corroboration only: it does not prove absence of runtime-created collections, indirect references, alternate representations or event-driven object activation.

## VPAK is already supported at the container level

`tools/inspect_vpak.py` correctly interprets the header as magic, **entry count**, name-table offset and name-table size. In particular, `0x110` at gameplay header +4 is **272 entries**, not an unsupported version number. Some older reports called this a version or an unparsed multi-container; their investigation-specific limitations should not be mistaken for the absence of the repository's earlier directory decoder.

Saved Ghidra/REA evidence corroborates the field layout:

- `0x64af20` iterates the count at header +4, begins at +0x10, advances five words per entry, and resolves names through header +8 plus entry +0. Evidence `ev_cbb15cd8c940ea9c36ece926e2be44a5f7af09a150f1edfe9e6df964d2fd703d`, [saved pseudocode](../../pseudocode/0x64af20.c).
- `0x664430` uses entry +4/+8 as BIN/VLT lengths and +0xc/+0x10 as their offsets, then passes the paired logical `.bin` and `.vlt` resources onward. Evidence `ev_86d6066f3666776b0f6816fe9a1892e5525d0f198876e660657da875bfb092ea`, [saved pseudocode](../../pseudocode/0x664430.c).
- Global startup `0x664780` loads attributes and later the named frontend entry; see [native findings](../../native-findings.md).

These saved observations concern executable SHA-256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. They are static evidence, not live loader tracing.

Each of the 272 gameplay VLT spans frames exactly as `NpeD`, `NrtS`, `NtaD`, `NpxE`, `NrtP`: **1,360 valid VLT chunks**, zero span overlaps and zero incomplete VLT spans. The generic BIN/BUN scanner cannot interpret this carrier by treating its count as a chunk byte length. VLT chunk lengths include their headers and use a different contract from generic BIN/BUN payload lengths.

Fresh `tools/jdlz.py` decoding additionally confirms `GLOBAL/gameplay.lzc` expands byte-for-byte to the 2,105,216-byte `gameplay.bin`. Compression transport is supported. This does not decode every event class or establish prop activation/reset behavior.

The frontend relocation parser also accepts the four zero padding bytes following complete `NrtP` records. Rejecting it solely because the payload length is not a multiple of 12 would be a parser mistake; see the retained [M5 carrier audit](../../m5/vehicle-audio-mapping-assets.md).

## MemoryFile directory evidence

All three files begin with eight zero bytes, magic `0x53219999`, then a member count. The following `count * 20` bytes form five-word rows. The observed row fields are key, stored offset, size word 0, stored extent word 1, and an address-like word. Every stored extent is in bounds, after its directory, and matches an installed payload or prefix. These names describe observed structure; the native loader and the address-like field's exact role have not been recovered in this pass.

For GlobalMemory, member 1 at `0x380` is the entire `attributes.bin` (689,728 bytes); member 2 at `0xa89c0` is the entire `GlobalB.lzc` (1,520,744 bytes). Other full matches include brakes geometry, English language resources, locale data, global frontend bundles and audio `.csi` resources. In particular member 20, key `0x4f22c252`, is the exact `SOUND/EVT_SYS/ENVIRO_AEMS.csi` payload. It must not be discarded as unrelated merely because the outer parser failed.

The ten shorter GlobalMemory members have size word 0 equal to the corresponding installed file size, while their stored extent is an exact initial byte prefix:

| Key | Identified installed resource | Logical size word | Stored prefix bytes |
| --- | --- | ---: | ---: |
| `da18a301` | `LANGUAGES/LanguageTextures.bin` | 57,344 | 356 |
| `29ee288f` | `GLOBAL/DYNTEX.BIN` | 10,035,456 | 5,060 |
| `0287bf4f` | `CARS/TEXTURES.BIN` | 1,120,576 | 15,108 |
| `3504e6f3` | `CARS/WHEELS/TEXTURES.BIN` | 4,607,808 | 2,852 |
| `5979c67b` | `CARS/WHEELS/GEOMETRY.BIN` | 21,512,896 | 21,200 |
| `4893aed1` | `CARS/SPOILER/GEOMETRY.BIN` | 5,062,272 | 9,808 |
| `ba246298` | `CARS/SPOILER_HATCH/GEOMETRY.BIN` | 4,949,952 | 9,488 |
| `6a5a6657` | `CARS/SPOILER_PORSCHES/GEOMETRY.BIN` | 3,256,384 | 9,808 |
| `eb0c32d0` | `CARS/SPOILER_CARRERA/GEOMETRY.BIN` | 4,918,912 | 9,808 |
| `8923a509` | `CARS/ROOF/GEOMETRY.BIN` | 3,352,768 | 10,768 |

A short stored prefix must not be treated as a malformed complete geometry file or assumed compressed data. Its remainder-fetch/reuse mechanism requires loader evidence. No substitute geometry or placements were synthesized.

All 25 InGame members and all 30 Permanent members match entire installed files. Two InGame audio FX payloads each match both `Garage.fx` and `Garage_Sml.fx`; their equal bytes are retained as multiple matches rather than inventing a unique name-to-key binding. The file-name/path matches identify source content; they do not by themselves recover audio DSP behavior or resource-key hashing.

## Remaining precise boundaries

1. VPAK container parsing and gameplay compression are supported; full gameplay class/field interpretation, activation and runtime overrides remain unresolved. No races, traffic or unrelated gameplay were implemented.
2. MemoryFile directory membership is fully accounted for in this installed sample. Native selection, partial-prefix completion, lifetime and load precedence are not proven. The three files should not be counted as independent additional copies of every contained prop resource.
3. The known ordinary-prop physics, compound collision, sequence and effect gaps remain real. Resolving these outer-format false positives does not resolve those gaps or establish exhaustive world taxonomy.
4. The installed file roster is broader than these six files. This follow-up does not establish that every other format or directory is irrelevant.

Validation was read-only: existing VPAK parser on all three carriers (274 total entries, zero overlaps, every VLT span exact), fresh gameplay JDLZ equality, 80 bounded MemoryFile members, 70 entire-file byte matches and 10 entire-stored-prefix matches. Only this Markdown report and its JSON evidence were added; runtime/parser code was unchanged during the root validation run.
