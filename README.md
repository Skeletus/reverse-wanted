# Need for Speed: Most Wanted (2005) — engine and file-format investigation

Open **Run Rockport Game.cmd** to launch the [standalone player](docs/rockport-engine/M12-STANDALONE.md).
See [controls and settings](docs/rockport-engine/M12-SETTINGS.md) for driving, display and audio options.

Open **Run Rockport Career.cmd** for [career profiles and the Challenge Series](docs/rockport-engine/M11-CAREER.md).
Use **Career Testing Grounds** in Rockport Editor for chapter, reward and save tests.

Open **Run Rockport Races.cmd** for the [Race Testing Grounds](docs/rockport-engine/M9-RACING.md).
Choose a local event, configure rivals and drive any of the six race modes.
The [data audit](docs/rockport-engine/M9-DATA.md) and [AI report](docs/rockport-engine/M9-DRIVERS.md)
describe the recovered inputs and outstanding fidelity questions.
The [race scenery report](docs/rockport-engine/M9-BARRIERS.md) covers the installed
arrow models, animation and collision. The [field test report](docs/rockport-engine/M9-MATRIX.md)
tracks finishes, losses and stalled drivers across all 217 events.

The reconstruction now includes a [standalone Rust BMW viewer](RUST.md), using
the original race car, blue/silver livery, wheels and textures. Launch it with
`Run BMW Viewer.cmd`. See [M1 acceptance evidence](analysis/m1-viewer/ACCEPTANCE.md)
and the [free-roam milestone plan](MILESTONES.md).

The [Rockport sector viewer](analysis/m2/ACCEPTANCE.md) now loads section 141
with original roads, buildings, textures and scenery transforms. Launch
`Run Rockport Viewer.cmd` (or pass `street` for the cafe intersection view).
M2 is complete: on 2026-10-13 the user compared the scene against the original
game and confirmed a visual match. Rendering limitations remain documented.

The [M3 driving prototype](analysis/m3/ACCEPTANCE.md) combines the original race
BMW and sector 141. Launch `Run BMW Free Roam.cmd` for throttle/braking, steering,
collision checks and a chase camera. M3 is complete: on 2026-10-13 the user confirmed the manual comparison passed
after the camera, curb-crossing and width corrections. Remaining physics
approximations are documented in the acceptance record.

The [M6.1.5 Rockport expansion](analysis/m6.1.5/README.md) replaces the previous
174-sector Rosewood allowlist with the installed spatial scenery inventory.
Launch `Run Rockport Free Roam.cmd`; ordinary interactive BMW driving also enables
full-map streaming. `--rosewood` remains a compatibility alias for `--rockport`.
Residency stays bounded. Original geometry/material and traversal limitations are
recorded in the milestone report; this is not a claim of complete map acceptance.
The [M4 evidence](analysis/m4/ACCEPTANCE.md) remains the historical Rosewood baseline.

M5 manual transmission uses **Q to downshift / E to upshift** through the recovered
original request and clutch path. Interactive driving defaults to manual;
`--transmission automatic` keeps the recovered automatic mode available. Reset
preserves the selected mode. See the [manual transmission evidence](analysis/m5/manual-transmission-native-evidence.md)
and [recording analysis](analysis/m5/gameplay-video/README.md). Suspension and map
boundaries are unchanged; original handling parity remains unmeasured.

Rockport Editor's **Audio** menu provides **Master Volume** (0�100%, default
50%) and **Mute/Unmute**, available during Play and Pause. Changes take effect
at the audio output with a short click-free ramp; muting preserves the selected
volume. Preferences are saved separately from projects in
`%APPDATA%/RockportEditor/audio.json` on Windows. All existing game sounds share
the final output gain; original assets and relative mix levels are unchanged.

M5 vehicle audio now connects the original BMW-selected Ginsu recordings,
the recovered eight-player CAR66 engine bank and skid-bank controls to the
simulated drivetrain and wheel state. Interactive
driving enables audio; `--no-audio` disables playback. See the
[CAR_TRANNY whine recovery and validation](analysis/m5/vehicle-audio-whine-pass.md) for active
original routines, reproducible WAV scenarios, and remaining audio dependencies.
The audio-only corrections preserve the player RPM cubic and add the original
floating engine-bank decoder, startup-gain lifecycle and ordinary shift sound
states. The separately recovered BMW-enabled CAR_TRANNY graph adds its original
speed/shift-controlled layer while preserving the existing engine stems. The reference MP3 is used for diagnostics, never runtime playback.

This workspace contains a static investigation of the supplied installation at
`D:\NFS MW\Need for Speed Most Wanted 2005`. It includes measurements, reusable
parsers, and a finding ledger. No original source-code recovery or runtime
behavior equivalence is claimed. The original installation has not been modified.
For M2 comparison, an isolated workspace copy of the original game was launched;
Computer Use access was denied, and the user chose manual comparison.

REA/Ghidra analyzed the executable, and **19 selected functions were decompiled**
to connect asset loading, compression, VPAK databases, resource chunks, and effect
creation. Read the [native engine findings](analysis/native-findings.md) for the
call flow, function addresses, and exact Evidence IDs.

## Scope and identity

The first pass focuses on the executable's engine components, the asset-loading
path, and the framing/compression of installed data files.

| Property | Observation |
|---|---|
| Primary executable | `speed.exe`, 6,029,312 bytes |
| SHA-256 | `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c` |
| PE machine / subsystem | `0x014c` (x86), subsystem 2 (Windows GUI) |
| Preferred image base / entry | `0x00400000` / `0x007c4040` |
| Code section | `.text`, 4,776,613 virtual bytes |
| CodeView record | `RSDS`, GUID `9b4ba937-25b1-4ffe-a718-617680c9194c`, age 9 |
| Embedded PDB path | `F:\mw\Speed\PC\CDMWCollectors\NfsMWCollectorsRelease.pdb` |
| Installed inventory | 3,090 files, 3,789,878,600 bytes, including help/install material |

Source: [PE observations](analysis/speed-pe.json) and
[inventory](analysis/asset-formats/inventory-summary.json).
The PDB path suggests a Collectors build lineage, but does not certify the patch
version or prove the executable is unmodified. No matching PDB was supplied.
Virtual addresses in this report refer only to this executable at its preferred
image base, not to a measured running process.

## Engine map from static evidence

| Layer | Evidence in this build | Interpretation / limit |
|---|---|---|
| Rendering | `Direct3DCreate9` import at IAT `0x8904a8`; 13 `d3dx9_26.dll` imports, including effect creation and matrix functions | Direct3D 9 rendering interface is present; shaders and render passes need further analysis |
| Input | `DirectInput8Create` at IAT `0x89001c` | DirectInput interface is present |
| Audio | Imports from `DSOUND.dll` and `WINMM.dll`; original Ginsu and ABKC controllers | [M5 player RPM transform, engine/skid playback and CAR66](analysis/m5/vehicle-audio-transformation-pass.md) are active; original master/spatial mixing and drivetrain whine remain incomplete |
| File I/O | `CreateFileA`, `ReadFile`, `SetFilePointer`, `GetFileSize` imports | File reading support; imports alone do not establish asynchronous behavior |
| Resource management | `ResourceFileSlotPool` at `0x8a892c`, `QueuedFileSlotPool` at `0x8a8a10`, `bFile System` at `0x8a8a80` | Resource objects and queued-file layer suggested by retained labels |
| World streaming | `Track Streaming Buffer` at `0x8a8c88`, `TRACKS\\STREAM%s.BUN` at `0x8a8cf4`, `TrackStreamerLoadingBar` at `0x8a89a0` | Track streaming subsystem suggested; selection/scheduling algorithms require code tracing |
| Model / texture management | `Ecstacy:ModelSlotPool` at `0x899d54`, car solid/texture pools at `0x8b4a2c` / `0x8b4a48` | Retained internal subsystem labels; not recovered original type definitions |
| Animation / shared libraries | `EAGL4::TAR`, `EAGL4Anim Memory Pool`, and `realcore\\6.24.00` source-path strings | EAGL and RealCore components are embedded; this does not identify one universal engine version |
| Attribute database | `Attrib::DatabaseLoadData` at `0x893cec`, class/collection labels at `0x893d08` / `0x893d20`; installed VPAK files | Structured attribute layer; record semantics remain unresolved |

Source: imports and file-backed ASCII observations in `analysis/speed-pe.json`.
The ASCII scanner also finds printable instruction bytes; only the specifically
identified labels above are used as string evidence. Pool labels are architectural
clues rather than proof of complete class layouts or call relationships.

### Embedded rendering effects

The PE resource directory contains **31 named `IDI_*_FX` resources**, totalling
455,140 bytes. These include `IDI_CAR_FX`, `IDI_WORLD_FX`, normal-map and depth
variants, shadow maps, skyboxes, particles, rain drops, frontend masks, screen
filters, and visual treatment. All start with `01 09 ff fe`. The car resource
contains labels such as `diffusemap`, `WorldViewProj`, `LocalEyePos`, and
`AmbientCoeff`. Together with `D3DXCreateEffectFromResourceA`, this supports an
embedded effects implementation. Bytecode instructions and pass execution order
are not reconstructed. Resource offsets, sizes, hashes and labels are in
[effect-resources.json](analysis/effect-resources.json).

## Installed asset formats

The extension `.BIN` does not identify a single format. Classify by header and
validated framing before parsing.

| Family | Observed framing / signature | Examples | What is established |
|---|---|---|---|
| General resource chunks | LE `u32 id`, LE `u32 payload_size`; next = current + 8 + size | Car geometry/textures, many GLOBAL/BUN resources | Exact EOF traversal in 670 of 706 nonempty BIN/BUN files |
| Geometry family | Outer chunk `0x80134000` | `CARS\BMWM3GTR\GEOMETRY.BIN` | Nested chunks and model labels; vertices/indices not decoded |
| Texture family | Outer chunk `0xB3300000` | Car textures/vinyls, HUD, dynamic textures | 44 JDLZ entries validated across five cars; seven DDS textures exported and visually verified |
| World stream bundle | Mixed geometry, texture, and other chunk families | `TRACKS\STREAML2RA.BUN` | 532,663,556 bytes, 12,218 top-level chunks, exact EOF traversal |
| Compressed assets | `JDLZ`, 16-byte header, decoded/compressed lengths | Four `.LZC` files | Decoder verified against three installed plain counterparts |
| Attribute containers | `VPAK` | `attributes.bin`, `FE_ATTRIB.bin`, `gameplay.bin` | Directory recovered: 274 named records with two bounded payload spans each; internal attribute semantics unresolved |
| Frontend packages | Chunk `0x00030203`; embedded `PkHd`, `.fng` names | `THINSCREEN_GLOBAL.BUN` | Frontend package context, not full UI serialization |
| Movies | FOURCC + LE **total** size; `MVhd`, `MV0K`, `MV0F`, `SCHl` | `.VP6` files | Multiplexed chunk framing, different size convention from resource chunks |
| Speech streams | `SCHl` start, not `BIGF` / `BIG4` | `copspeech.big`, `NISAudio.big` | Initial media segments validate; padding/index handling unresolved |
| Audio banks | `ABKC` / `Gnsu20` observed in representative files | `.ABK` / `.GIN` | Signatures only; playback/sample decoding unresolved |

See [detailed format findings](analysis/asset-formats/findings.txt),
[headers](analysis/asset-formats/headers.json),
[chunk walks](analysis/asset-formats/chunk-walks.json), and
[nested observations](analysis/asset-formats/representative-details.json).
Matching framing establishes structure, not the semantic meaning of every field.

### Recovered car texture metadata

Five sampled car texture packs contain 55 indexed compressed records. **44 JDLZ
records decode and pass every tested layout check; 11 HUFF records remain
undecoded.** A 24-byte directory record stores a repeated key, absolute stream
offset, packed length, decoded length and two unresolved fields. Each decoded
JDLZ record ends in 156 bytes of metadata containing a name, repeated key,
pixel-size fields, width/height candidates, and `DXT1`/`DXT3` tags.

Across all 44 decoded entries, dimensions predict exactly the prefix size using
the corresponding DXT block-size formula. Seven BMWM3GTR entries were then
exported as DDS, decoded with Pillow, and visually checked: interior, badging,
grille, and tire imagery are coherent. Mip handling and GPU upload remain unobserved.
BMWM3GTR examples include a 512×512 DXT1 interior texture, a 256×256 DXT3 badging
texture, and a 32×32 DXT3 headlight texture.

See [field offsets and limits](analysis/asset-formats/texture-findings.txt),
[BMWM3GTR inventory](analysis/asset-formats/bmwm3gtr-textures.csv), and
[cross-validation](analysis/asset-formats/texture-layout-validation.json).

![Decoded BMWM3GTR textures](analysis/asset-formats/texture-preview/contact-sheet.png)

The DDS exporter is `analysis/asset-formats/extract_texture_dds.py`. It rejects
unsupported compression by default; `--skip-unsupported` explicitly skips and
lists the three HUFF entries. It refuses existing output directories.

### Recovered VPAK directory

The three supplied VPAK files validate against this empirical directory layout:

```text
0x00  char[4]  "VPAK"
0x04  u32 LE   directory entry count
0x08  u32 LE   absolute name-table offset
0x0c  u32 LE   name-table byte length
0x10  entries[count], 20 bytes each:
        u32 LE name offset relative to name table
        u32 LE payload A length
        u32 LE payload B length
        u32 LE absolute payload A offset
        u32 LE absolute payload B offset
```

`attributes.bin` contains one entry named `db`; `FE_ATTRIB.bin` contains one
named `frontend`; `gameplay.bin` contains 272 entries, including
`10_2_1_sprint`, `10_3_1_knockout`, and `10_4_1_tollbooth`. All names terminate
inside the name tables. All 548 payload spans remain in bounds and do not overlap.
Each of the 274 B payloads traverses exactly using FOURCC + little-endian total
chunk size; observed byte-order tags include `NpeD`, `NrtS`, `NtaD`, `NpxE`, and
`NrtP`. Subsequent decompilation of `0x664430` identifies A as the logical `.bin`
payload and B as `.vlt`; `0x64af20` corroborates the directory stride and name
lookup. Attribute field types, pointer fixups, and dependency hashes are not
decoded. See [native VPAK evidence](analysis/native-findings.md).

Evidence: [base attributes](analysis/vpak-attributes.json),
[frontend](analysis/vpak-frontend.json), [gameplay](analysis/vpak-gameplay.json).
The reproducible parser is `tools/inspect_vpak.py`.

### Validated JDLZ decoding

The header is `JDLZ`, bytes `02 10 00 00`, a little-endian decoded length at
offset 8, and a little-endian compressed length at offset 12. The decoder uses
literal bytes and overlapping backwards references with two flag streams.

| Input | Comparison | Decoded bytes | Result |
|---|---|---:|---|
| `GLOBAL\gameplay.lzc` | `gameplay.bin` | 2,105,216 | Byte-for-byte equal |
| `GLOBAL\GlobalB.lzc` | `GLOBALB.BUN` | 2,803,648 | Byte-for-byte equal |
| `GLOBAL\InGameB.lzc` | `InGameB.bun` | 946,264 | Byte-for-byte equal |
| `FRONTEND\FrontB.lzc` | No installed plain counterpart | 6,677,024 | Declared output length reached; not independently byte-compared |

All four streams leave one byte after the decoder reaches the declared output
length. Its meaning is not established. Hashes and consumed byte counts are in
[JDLZ validation](analysis/asset-formats/jdlz-validation.json).

## Local modifications / wrappers

This installation includes an ASI plugin and local DLL wrappers. They should be
accounted for before attributing observed runtime behavior to `speed.exe` alone.

* `dinput8.dll` contains the debug path
  `C:\projects\Ultimate-ASI-Loader\bin\x86\Release\dinput8.pdb`.
* `d3d9.dll` contains `C:\projects\d3d9-wrapper\data\d3d9.pdb`, `FPSLimit`,
  and `\d3d9.ini`. The installed INI specifies `FPSLimit = 60`.
* `scripts\NFSMostWanted.WidescreenFix.asi` is present. Its INI enables HUD/FOV,
  shadow, and rearview mirror fixes, among other settings.

These are file/configuration observations. Actual DLL resolution and applied
hooks have not been observed at runtime. PE metadata/hashes are saved in
`analysis/dinput8-pe.json`, `analysis/d3d9-pe.json`, and
`analysis/widescreen-pe.json`.

## Reusable tools

The Python tools use only the standard library. Run commands from this workspace.
They read the supplied files; explicit decoder output must be a new file.

```powershell
python tools/inspect_pe.py 'D:\NFS MW\Need for Speed Most Wanted 2005\speed.exe' analysis/speed-pe.json
python tools/inspect_chunks.py 'D:\NFS MW\Need for Speed Most Wanted 2005\CARS\BMWM3GTR\GEOMETRY.BIN'
python tools/jdlz.py 'D:\NFS MW\Need for Speed Most Wanted 2005\GLOBAL\gameplay.lzc' --compare 'D:\NFS MW\Need for Speed Most Wanted 2005\GLOBAL\gameplay.bin'
python analysis/asset-formats/inspect_textures.py 'D:\NFS MW\Need for Speed Most Wanted 2005\CARS\BMWM3GTR\TEXTURES.BIN'
python tools/inspect_effect_resources.py 'D:\NFS MW\Need for Speed Most Wanted 2005\speed.exe' analysis/effect-resources.json
python tools/inspect_vpak.py 'D:\NFS MW\Need for Speed Most Wanted 2005\GLOBAL\gameplay.bin' --output analysis/vpak-gameplay.json
```

The chunk/media and JDLZ utilities passed 13 focused checks, including actual
installed-file comparisons, truncated/malformed input, invalid backwards
references, output limits, and overwrite refusal. Results are in
[utility-validation.json](analysis/asset-formats/utility-validation.json).

## Native analysis status

REA 6.2.0 / Ghidra 12.1.4 completed default analysis: **26,067 procedures and
5,613 analyzed strings**. Nineteen selected functions have saved pseudocode,
assembly, references, and body ranges. These are static analysis results, not
the original source tree.

* [Native findings and Evidence IDs](analysis/native-findings.md)
* [Function index](analysis/function-index.json) and [pseudocode](analysis/pseudocode/)
* [Canonical REA evidence bundle](analysis/rea-evidence-bundle.json): 34 records
* [REA analysis snapshot](analysis/rea-analysis-snapshot.json): retained observations
* [Coverage and unresolved questions](analysis/finding-ledger.json)

The default startup deadline was too short for this executable. A task-local
client (`tools/rea_session.mjs`) allowed a longer run without changing installed
configuration. Analysis finished, the snapshot and evidence were exported, and
the native session was closed. The snapshot preserves collected observations;
it is not a saved complete Ghidra project or a complete game decompilation.

## Residual questions

* What is the complete asynchronous load scheduler and resource lifetime model?
* What are the internal VLT field types, dependency hashes, and inheritance layouts?
* What are the complete mesh vertex/index/material formats?
* How do HUFF-compressed texture entries decode, and what are the remaining metadata/mip fields?
* How do track sectors select and evict streaming chunks?
* How are audio banks, speech indexes, and padding interpreted?
* Which differences belong to the executable build and which to installed plugins?

This is an initial engine/file-format reconstruction, not a complete game
decompilation. Findings are specific to the supplied installation and retain
unresolved payload schemas and runtime behavior explicitly.
