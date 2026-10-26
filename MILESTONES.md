# Independent Rust free-roam reconstruction

The target is a standalone Rust implementation that uses locally installed Most Wanted (2005) assets to drive the BMW M3 GTR across Rockport. The original installation remains read-only input. The implementation must not patch, inject into, emulate, or delegate gameplay to `speed.exe`. Original assets must not be distributed with the workspace.

## Acceptance gates

| Milestone | Acceptance evidence required | Current status |
|---|---|---|
| M1: BMW viewer | Original vehicle geometry and textures rendered in an independent Rust window; interactive camera verified | **Complete — accepted 2026-10-13; user verified orbit, pan, zoom and reset** |
| M2: sector viewer | One original Rockport sector rendered with geometry, materials and transforms; comparison with original game | **Complete — accepted 2026-10-13; user compared the scene against the original game and confirmed a visual match** — [evidence and limits](analysis/m2/ACCEPTANCE.md) |
| M3: driveable BMW | Input, vehicle motion, collisions and chase camera integrated in that sector; behavior compared with original executable | **Complete — accepted 2026-10-13; user confirmed the manual comparison passed after camera, curb-crossing and width corrections** — [evidence and limits](analysis/m3/ACCEPTANCE.md) |
| M4: Rosewood free roam (user-scoped) | Continuous traversal of Rosewood roads with automatic sector streaming and bounded resources | Implemented — 174-sector asset coverage, cross-sector driving and GPU streaming checks passed; user driving acceptance pending; whole Rockport excluded |
| M5: original BMW handling | Executable-derived dynamics and matched acceleration/braking/steering/cornering comparisons | In progress — [active contact, suspension, tire forces and rigid-body path](analysis/m5/force-path-integration.md); native world/material adapters and matched original-game comparisons remain open; M4 geography preserved |

Passing a parser test, exporting a mesh, or drawing a substitute mesh does not satisfy M1. Scripted camera motion does not establish operating-system input handling. An approximate vehicle controller does not establish original physics equivalence. Every acceptance record must state what was actually measured.

## M1 evidence and implementation

Reuse [the investigation](README.md), [native findings](analysis/native-findings.md), [function index](analysis/function-index.json), [initial geometry findings](analysis/m1/geometry-findings.md), and [HUFF/texture findings](analysis/m1-viewer/huff-findings.md). Pseudocode and evidence IDs retain original function identities; interpretations distinguish native-derived facts from empirical format findings and unresolved behavior.

| Subsystem | Established result | Remaining acceptance or limitation |
|---|---|---|
| Chunk framing | Checked ID/payload-length records; native advance by eight bytes plus payload size | Only the sampled container profiles are supported |
| BMW solid/vertex data | 98 race-car and 97 road-car solids decoded; race viewer selects 17 source solids and instances wheels/brakes | Alternative LODs and damage/decal overlays excluded; static pose does not establish suspension behavior |
| Faces/material draws | Checked u16 triangle lists, material ranges and texture bindings; race scene renders 70 draws / 15,840 triangles | Original shader behavior remains outside M1 acceptance |
| BMW textures | All 11 race-car and ten road-car textures decode; original PSRTEST design/mask supply the race livery | Independent diffuse compositor, lighting and glass; no original shader-equivalence claim |
| Shared textures | 127 global DXT/P8/BGRA textures decoded, including required shared car materials | Only sampled texture profiles supported |
| Rendering/window | Original race BMW visibly rendered in standalone Rust on AMD Vega 8 / Vulkan; GPU captures retained | No world rendering or driving functionality yet |
| Viewer camera | Scripted GPU checks passed; user personally verified orbit, pan, zoom and reset on 2026-10-13 | Viewer camera is separate from the future original chase camera |

The native HUFF implementation at `0x64dca0` and wrapper `0x6500f0` were reused from existing evidence. The plain texture loader `0x5078e0` confirms 124-byte texture descriptors and 32-byte format records. Native draw consumer `0x6d7660` supplies triangle-list submission, base vertex zero and the material draw fields. These results remove the original compression and draw-partition blockers without requiring another whole-executable decompilation.

The default is BMWM3GTRE46, the race variant selected by the user. The original M3GTRCAREERSTART preset references PSRTEST; its design and mask are decoded directly from the installed VINYLS.BIN. See [livery evidence](analysis/m1-viewer/livery-findings.md) and [native static wheel placement](analysis/m1-viewer/assembly-findings.md). Asset tests cover both supported BMW variants.

## M1 acceptance record

Completed evidence is retained in [the acceptance record](analysis/m1-viewer/ACCEPTANCE.md):

1. A successful standalone Rust launch and GPU adapter/runtime record.
2. An asset report linking displayed meshes/materials/textures to original local asset records, with assembly choices and unresolved substitutions disclosed.
3. Actual captured rendered views showing the vehicle and its original textures, inspected for obvious geometry/material/attachment errors.
4. The user's explicit confirmation that interactive orbit, pan, zoom and reset work. Scripted self-tests supplement this manual acceptance; automated Windows input verification was interrupted and is not claimed complete.
5. Passing format/asset tests and appropriate build/lint checks, plus confirmation that original inputs remain unchanged.

Default livery or original shader equivalence must not be claimed without validation. M1's inspection camera may differ from the later original chase-camera reconstruction. M1 does not imply driveability, recovered physics or world rendering.

## Workspace architecture

- `nfsmw-formats`: safe, dependency-free Rust interpretation of observed proprietary assets and compression.
- `nfsmw-inspect`: bounded read-only CLI.
- `nfsmw-render`: `wgpu` graphics, `winit` window/input, `glam` camera mathematics and capture output.
- `nfsmw-viewer`: original-game asset selection/scene integration and application entrypoint.

No replacement game engine is used. Keep asset decoding separate from GPU upload, scene assembly, future world streaming, vehicle simulation and gameplay. Reject unsupported data explicitly. Use synthetic fixtures and opt-in local-asset tests rather than embedding proprietary assets.

[Run commands and reproducible tests](RUST.md) include six format/asset integration tests and one viewer attribute test against the installation, viewer validation and scripted GPU captures. M2 now also passes its acceptance gate for sector 141. M3 is also accepted following the user's manual driving comparison. M4 is now scoped by the user to Rosewood only: continuous traversal with sector streaming and resource management. Full Rockport remains outside this milestone.

Police, racing events, opponents, traffic, career, Blacklist and full menus remain excluded. Only a documented minimal dependency may expand that scope.

