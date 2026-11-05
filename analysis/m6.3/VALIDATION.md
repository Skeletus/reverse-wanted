# Validation

Before M6.3 changes: 297 ordinary workspace tests and 57 installed-asset tests passed;
strict workspace/all-target Clippy passed. Logs: `validation/baseline-*.log`.
The baseline formatting check already failed; its exact differences are retained.

New evidence includes bounded parser mutation/alignment tests, installed 13,484-row
handle resolution, exact 284 supported asset joins, original sector draw ownership,
dynamic contact/momentum/sleep/CCD tests, and runtime reset/deduplication tests.
`cargo test --workspace` completed successfully: **318 passed, 62 installed-asset
tests ignored, zero failures** (`validation/final-workspace.log`).
`NFS_MW_ROOT='D:/NFS MW/Need for Speed Most Wanted 2005' cargo test --workspace
-- --ignored` completed successfully: **62 passed, zero failures**
(`validation/final-installed.log`). This includes the eight-case original-placement
matrix (two sectors × 20/60/120/180 km/h), authored prop lifecycle, existing BMW
force/handling/audio/camera cases, static collision cases, ground contact, editor
world reachability and both repaired tunnel reload tests.

Workspace formatting still fails (`validation/final-format.log`); it also failed
before the milestone. New M6.3 Rust files pass an explicit rustfmt check
(`validation/new-files-format.log`). Existing edited integration files retain
formatting differences; a workspace-wide formatting cleanup was not performed.
`cargo clippy --workspace --all-targets -- -D warnings` and `cargo build --workspace`
both passed (`validation/final-clippy.log`, `validation/final-build.log`). The first
Clippy attempt rejected test-module ordering in `props.rs`; moving the unchanged
tests after the implementation resolved it. The failed attempt is retained in
`validation/clippy-test-module-order-failure.log`.

The built editor's `--smoke-test` passed at 522 frames, viewport 1072×792,
catalog size 10. It exercised cancellation of preparation, Play, Pause, 100 exact
neutral Steps, Resume and Stop, with unchanged document bytes. Report and captures:
`validation/editor-smoke/`. This is automated lifecycle/render evidence, not
manual driving, audio acceptance or an original-game comparison.

[Capture notes](validation/CAPTURE-NOTES.md) identify original placements,
telemetry, camera framing failures and failed diagnostic spawn attempts. These
are reconstruction captures, not original-game recordings. See also the
[authored prop instructions](AUTHORED-PROPS.md).

Representative reconstruction frames, before and 12 ticks after contact:

![Original cone before impact](validation/sector171-60-clear/before.png)
![Original cone displaced after impact](validation/sector171-60-clear/after-012.png)

The fixed diagnostic camera and initial-sector-only scene limit these images.
Later frames cross the camera near plane and are not suitable presentation views.
No original-game trajectory, visual-effect or breakage parity is established.

## Manual Rockport Editor checks

1. Configure the existing original installation and open an ordinary project.
2. Use `inventory/supported-runtime-props.csv` for an exact original source position,
   scene and disk owner; do not manually add a duplicate of that original prop.
3. Enter Play and open the existing collision inspection panel. The new
   **Original props (read-only)** window lists GPU-ready sources, category,
   identity, parameters, state, velocities and effect references.
4. Approach a cone at 20 km/h, then reset/repeat at 60/120/180 km/h. Test centered and
   offset contacts. Inspect original draw motion, vehicle slowdown, rotation,
   world contact, settling and repeated impacts. No impact audio is expected yet.
5. Pause during motion; verify no movement. Step once; Resume; Stop. Confirm
   original poses return and document/Undo history did not receive simulated edits.
6. Drive away until the owner unloads and return within 180 simulated seconds;
   an impacted source should remain hidden. Reload after expiry and verify reset.
7. Repeat with a pylon and near supported road/wall geometry. Report unsupported
   scaled-pylon diagnostics rather than expecting invented behavior.

Original-game comparisons, all requested prop environments and exhaustive manual
editor acceptance are not claimed by these instructions. Existing tunnel coordinates
(1713.98,229.13,-4314.65) and(151.33,222.22,-2030.25) retain their prior geometry.
