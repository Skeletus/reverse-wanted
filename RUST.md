# Standalone Rust BMW M3 GTR viewer

**M1 is complete, accepted 2026-10-13.** The user verified interactive orbit, pan, zoom and reset. The workspace separates original-asset decoding, GPU rendering, and BMW scene assembly. It never loads or delegates execution to `speed.exe`; the installation is read-only input. See [M1 acceptance evidence](analysis/m1-viewer/ACCEPTANCE.md) and [the milestone gates](MILESTONES.md).

## Run the viewer

Double-click `Run BMW Viewer.cmd`, or run from this workspace in PowerShell:

```powershell
$env:NFS_MW_ROOT = 'D:\NFS MW\Need for Speed Most Wanted 2005'
cargo run -p nfsmw-viewer -- --validate
cargo run -p nfsmw-viewer
```

The first command validates asset/scene assembly without opening a window. The second opens the original race BMW (`BMWM3GTRE46`) with its career-start PSRTEST livery. Use `--car BMWM3GTR` for the silver road variant. An explicit path can replace the environment variable:

```powershell
cargo run -p nfsmw-viewer -- --game-root 'D:\NFS MW\Need for Speed Most Wanted 2005'
```

Viewer controls are left-drag or arrow keys to orbit, right/middle-drag or `W/A/S/D` to pan, wheel or `+`/`-` to zoom, `R` to reset, and `Esc` to quit. This is an inspection camera, not the original chase camera.

Optional verification captures:

```powershell
cargo run -p nfsmw-viewer -- --capture-dir 'analysis/m1-viewer/manual-captures'
cargo run -p nfsmw-viewer -- --self-test --capture-dir 'analysis/m1-viewer/scripted-captures'
```

With a capture directory, `P`/`F12` writes a PNG and camera metadata. `--self-test` renders and captures scripted camera states, then exits. It exercises the shared camera math and GPU path; it does not establish that operating-system mouse/keyboard input works. Interactive input requires separate acceptance evidence. Capture/report directories are explicit local outputs and must not point into the game installation.

The career-start preset's PSRTEST livery selection is supported by original asset records. Its RGB and grayscale mask are composed over a silver base in Rust. The viewer uses simplified lighting and glass; the original paint compositor, reflections, gloss and shader equivalence remain unverified. See [livery evidence](analysis/m1-viewer/livery-findings.md).

Cargo may download the declared Rust platform/graphics dependencies on the first build. Build products go to the ignored `target/` directory. No game assets are downloaded or bundled. After dependencies are cached, add `--offline` to Cargo commands to avoid network access.

## Inspect original assets

```powershell
cargo run -p nfsmw-inspect -- solids "$env:NFS_MW_ROOT\CARS\BMWM3GTR\GEOMETRY.BIN"
cargo run -p nfsmw-inspect -- meshes "$env:NFS_MW_ROOT\CARS\BMWM3GTR\GEOMETRY.BIN"
cargo run -p nfsmw-inspect -- textures "$env:NFS_MW_ROOT\CARS\BMWM3GTR\TEXTURES.BIN"
cargo run -p nfsmw-inspect -- chunks "$env:NFS_MW_ROOT\CARS\BMWM3GTR\GEOMETRY.BIN"
```

These commands read one explicit local file and print observations; they do not extract files. In the investigated installation:

- Geometry has 97 indexed solids, 31,691 vertices, 75,636 in-range indices, and 238 material records. These include alternative parts/LODs, not a complete assembled-car draw list.
- All ten BMW texture records now decode, including the three HUFF records. Their first levels are DXT1/DXT3, and Rust converts them to RGBA.
- The global plain texture packs decode 127 textures into 9,898,240 RGBA bytes, including carbon fibre, underbody, window mask, license plate and doorline textures.
- The geometry chunk walk reaches EOF with 1,272 chunks including padding. This is not a mesh count.

The default race variant has 98 solids, 35,627 vertices, 81,351 indices and 220 material records. The viewer selects 17 source solids and instances wheels/brakes to submit 70 draws / 15,840 triangles, avoiding duplicate BASE/windows, alternative LODs and damage/decal overlays. All 11 race textures decode. Original attribute records plus native `0x737ad0` provide the static wheel positions; geometry markers provide brake offsets. This does not implement suspension or driving physics.

## Crates and responsibilities

| Crate | Responsibility | Boundary |
|---|---|---|
| `nfsmw-formats` | Safe, dependency-free chunk, geometry, mesh, compression and texture readers | Observed PC profiles; unsupported variants remain explicit errors/data |
| `nfsmw-inspect` | Bounded file-reading CLI for asset inspection | No rendering or vehicle simulation |
| `nfsmw-render` | `wgpu` GPU upload/draws, `winit` window/input, `glam` camera math, PNG captures | Minimal independent lighting/material rendering; no proprietary asset interpretation or original engine replacement |
| `nfsmw-viewer` | Game-root selection, BMW asset/scene integration, reporting and renderer startup | M1 viewer only; no physics, world streaming, races, traffic or career |

The renderer uses `bytemuck` for buffer conversion, `pollster` for asynchronous setup, and `image` for PNG output. These are platform/math/image services, not an existing game engine. Game-specific interpretation and integration live in the Rust workspace.

Key format modules:

| Module | Implemented interpretation | Evidence / limitation |
|---|---|---|
| `chunk` | Checked little-endian ID/payload-length framing and bounded traversal | Native `0x6589a0` / `0x64a9c0`; sampled high-bit nesting profile |
| `geometry` | Indexed uncompressed solid names, keys, raw headers and framed mesh regions | Compressed/unequal-size solid variants unsupported |
| `mesh` | Format-4 36-byte vertices, u16 indices, 104-byte materials and checked draw partitions | Native declaration/loader evidence plus draw consumer `0x6d7660`; other vertex profiles unsupported |
| `jdlz` | Bounded literals and near/far overlapping copies | Three installed compressed/plain pairs compare byte-for-byte |
| `huff` | Native-derived canonical Huffman decoding with escape literals/repeats/end marker | Native `0x6500f0` / `0x64dca0`; all three BMW samples decode |
| `texture` | Indexed compressed PC TPK metadata and first-level DXT validation | JDLZ/HUFF; no original material shader equivalence claim |
| `dxt` | DXT1 and DXT3 to RGBA, including transparency and explicit alpha | Standard block layout; original GPU rounding/shading not established |
| `plain_tpk` | Plain global DXT/P8/BGRA textures and selected compressed P8 vinyl records | Native 124/32-byte record strides; remaining offset/alignment interpretation documented from assets |

See [geometry findings](analysis/m1/geometry-findings.md), [HUFF/global texture findings](analysis/m1-viewer/huff-findings.md), and [native pseudocode](analysis/m1-viewer/pseudocode/). Original function addresses and evidence IDs are retained there.

## Reproducible validation

```powershell
cargo test --workspace
$env:NFS_MW_ROOT = 'D:\NFS MW\Need for Speed Most Wanted 2005'
cargo test --workspace -- --ignored
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

Default tests use synthetic data. Six format/asset tests and one viewer attribute test require the local installation and fail if opted in without `NFS_MW_ROOT`. They validate:

- Three JDLZ/plain files byte-for-byte.
- All ten BMW texture keys, dimensions, formats and decoded RGBA lengths.
- All 97 solid directory targets, mesh bounds, vertices, indices and material draw partitions.
- All 127 global texture records, their total RGBA size, and independently checked pixels spanning DXT1, P8 and direct BGRA formats.
- The race car's 98 meshes, 11 textures, PSRTEST design/mask pixels and career-start preset link; both BMW attribute layouts and static wheel heights.
- Rejection of corrupted geometry keys/ranges, unsupported vertex formats, NaNs, invalid indices, material starts outside the index range, and global pixel offsets outside their data chunk. Mutations occur only in memory.

The asset suite passed after these additions. Visible GPU renders and the user's interactive camera verification complete the M1 acceptance gate. No original game behavior equivalence is claimed by this test suite.

## Rockport sector viewer (M2)

`nfsmw-sector-viewer` loads original section 141 using the new scenery/world-mesh
readers and absolute-offset plain TPK decoding. `Run Rockport Viewer.cmd` opens
an overview; pass `street` or `map` for reproducible comparison views. See
[acceptance status, commands and material limitations](analysis/m2/ACCEPTANCE.md).
M2 was accepted on 2026-10-13 after the user's manual original-game comparison. The workspace
now has 27 default tests and 10 original-asset tests; all passed after M2 additions.

## Driving in sector 141 (M3 complete)

Accepted 2026-10-13 following the user's manual original-game comparison and
camera, curb-crossing and width corrections.

`nfsmw-drive` combines the two accepted asset assemblers with `nfsmw-vehicle`
fixed-step dynamics and `nfsmw-render`'s dynamic mesh/camera interface. Launch
`Run BMW Free Roam.cmd`. W/Up accelerates; S/Down brakes then reverses; A/D or
Left/Right steer; Space applies handbrake braking; R resets; F12 captures.
Only sector 141 is loaded. Read [M3 evidence and explicit physics limitations](analysis/m3/ACCEPTANCE.md)
before interpreting the provisional handling as original-game equivalence.

## Rosewood streaming (M4 scope)

Launch `Run Rosewood Free Roam.cmd`, or add `--rosewood` to `nfsmw-drive`.
The original sector141 mode remains available without this flag. Controls are
unchanged. See [M4 coverage, resource budgets and tests](analysis/m4/ACCEPTANCE.md).
