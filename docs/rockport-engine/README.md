# Running Rockport Engine

Use `Run Rockport Editor.cmd`, or:

```powershell
$env:NFS_MW_ROOT = 'D:\NFS MW\Need for Speed Most Wanted 2005'
cargo run --offline -p rockport-editor
cargo run --offline -p rockport-editor -- --project 'D:\Projects\MyRockport'
cargo run --offline -p nfsmw-drive -- --project 'D:\Projects\MyRockport'
cargo run --offline -p nfsmw-drive -- --project 'D:\Projects\MyRockport' --validate-project
```

Without `--project`, the standalone keeps the legacy command-line path. All launchers
invoke Cargo so an old executable is not silently used after source edits.

In the editor, select a layer, choose a catalog asset / point / route / spawn tool
and click visible world geometry. Right-drag looks around; WASD moves the free camera;
Q/E moves down/up (Y up), Shift multiplies speed by eight, and F focuses the selected
entity. The navigation bar provides a 1–500 m/s speed slider, editable camera XYZ,
and a browser of all 605 spatial sectors with direct relocation and retry of failed
loads. Residency is bounded; the registered count is not the loaded count.
Select entities through the hierarchy or viewport.
Move/Rotate handles and numeric fields edit own entities only. Route points may be
selected separately. Their placement does not validate collision or navigation.
Translation uses red X, green Y and blue Z arrows; rotation uses three world-axis
rings (BMW spawn: Y only). Hover/drag highlights yellow. One left-button drag is one
Undo operation; Escape or focus loss cancels its preview. Handles draw over geometry
and retain a stable logical screen size. Right-drag remains camera navigation.

Save All reports individual failures. Open and Reload explicitly discard current
edits only after the displayed action is selected. Save As creates a new project
directory and identity. Original assets are never copied. Recovery is offered
separately and does not overwrite official files.

Play validates a temporary snapshot. Height adjustments and supported omissions
require acceptance. Pause/Resume/Step/Stop operate on that temporary session;
Step advances 1/120 s with neutral controls and paused audio.

## Validation

```powershell
cargo test --offline --workspace
cargo test --offline --workspace -- --ignored
cargo clippy --offline --workspace --all-targets -- -D warnings
cargo run --offline --manifest-path crates/rockport-integration-probe/Cargo.toml
cargo run --offline -p rockport-editor -- --smoke-test 'analysis/rockport-engine/new-smoke'
cargo run --offline -p rockport-editor -- --h8-capture 'analysis/rockport-engine/new-coverage'
```

Use a new output directory for every capture. Synthetic smoke tests do not certify
physical keyboard/mouse behavior, original-game parity or complete MVP acceptance.
See `STATUS.md` for measured results and remaining gates.
The H8 capture harness creates a temporary marker fixture, visits distant sectors
in Edit Mode and captures GPU textures. It does not save a project or recovery set.
Its before-gizmo image replays the previous drawing algorithm over the current
world image; it is not a screenshot of the old application. See
`H8-EDITOR-FIXES.md` for evidence and outstanding manual acceptance.
