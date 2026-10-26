# M1 — BMW M3 GTR viewer: complete

Accepted **2026-10-13** (America/Lima). The user explicitly confirmed that
interactive **orbit, pan, zoom and reset** work, completing the final acceptance
check. Automated Windows input verification had been interrupted by a physical
Escape press; this record credits the user's manual verification, not a completed
automation run.

## Acceptance evidence

| Criterion | Verified result |
|---|---|
| Original vehicle geometry and textures | BMWM3GTRE46 race assets decoded in Rust; 17 selected source solids, instantiated wheels/brakes, 70 draws and 15,840 triangles |
| Original iconic livery | PSRTEST design `849FF2F5` and mask `02C984A0`; original M3GTRCAREERSTART preset provides the selection evidence |
| Standalone Rust window | Successful rendering on AMD Radeon Vega 8, Vulkan; no execution of or delegation to speed.exe |
| Interactive camera | User verified orbit, pan, zoom and reset in the running viewer |
| Repeatable checks | 22 default unit tests and seven opted-in original-asset/attribute tests passed; saved logs linked below |

The original installation was used as read-only input. Captures and build outputs
are local workspace artifacts; original game assets are not bundled with the viewer.

## Reproducible artifacts

- [Rendered original BMW](m1-final-candidate/01-initial.png).
- [GPU and initial camera record](m1-final-candidate/01-initial.txt).
- [Complete material/assembly report](m1-final-candidate/asset-report.txt).
- Five scripted GPU captures in `m1-final-candidate`: initial, orbit, zoom, pan and reset.
- [Default test log](tests.txt) and [original-asset test log](original-asset-tests.txt).
- [Assembly and native static wheel placement](assembly-findings.md).
- [Career-start livery evidence](livery-findings.md).
- [Compression and texture evidence](huff-findings.md).
- [Native function index](function-index.json), `pseudocode/`, `rea/`,
  `evidence-bundle.json` and `rea-analysis-snapshot.json` preserve the investigation.

Launch using `Run BMW Viewer.cmd` in the repository root, or follow [RUST.md](../../RUST.md).

## Scope and limits

This completes the requested vehicle-viewer milestone. Lighting, glass and the
diffuse paint compositor are independent viewer implementations; original shader
or visual equivalence is not claimed. Wheel placement uses recovered static
frontend data, not a suspension simulation. The camera is an inspection camera.
Driving, collision physics, chase-camera behavior and Rockport rendering remain
M2–M4 work.
