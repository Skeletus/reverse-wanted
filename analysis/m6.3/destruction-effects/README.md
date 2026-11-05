# M6.3C — original storefront destruction and effects

This increment adds one verified storefront archetype at its two original Rockport placements. The284 accepted cones/pylons retain their existing vehicle-unaffected movable response. Original installed files remain read-only; runtime destruction is temporary and never edits project layers.

The supported source is `XO_Campus_BreakDoor01_1`, attribute `cc712dd6`, root solid `94cdab18`, collision model `b49b5a9f`. A qualifying pinned contact runs the original `glasswindow_seq`: six original glass meshes spawn, then the whole source is hidden. There is no generic fragment explosion or replacement asset. Four fragments have local effect markers and can run `glasswindow_frag_seq` after their first qualifying collision.

Shatter audio uses the original `sfx_glass_shatter` mapping and collision bank. Particle playback uses the original `glasstrail1` group, decoded emitter fields and InGameB textures. Native sequence guards prevent repeated persistent-contact dispatch. Finite particles, visibility-driven fragment retirement, owner cleanup and session reset bound resource use.

## Support boundary**Final status (2026-11-04): implemented storefront subset; full M6.3C acceptance not yet met.** Existing-artifact validation passes 431 tests, the editor lifecycle smoke, standalone project validation and both final capture sequences. Fresh Cargo tests/builds are blocked by missing MSVC runtime libraries. Original sector-unload fragment persistence, complete impact-audio coverage and end-to-end editor/standalone storefront acceptance remain open. See [VALIDATION.md](VALIDATION.md) for the criterion-by-criterion decision.

- **1 destructible archetype,2 original-world placements,6 original fragment meshes.**
- Source release threshold150 is approaching normal momentum, not a high-speed-only damage threshold. A1300kg BMW can release it at very low speed; the low-speed non-destructive test must actually contact below that threshold.
- Source particle marker lookups fail for this specific hierarchy; source destruction plays its mapped sound, while qualifying fragment impacts emit particles. Flattening nested markers would create incorrect extra effects.
- The original fourth glass emitter has a nonpositive emission count under its stored rate fields; it is explicitly diagnosed rather than replaced.
- Other glass, fences, signs, crates and barriers remain inventory candidates, not supported destructibles. Large scripted Pursuit Breakers remain excluded.

The contact solver, spatial audio, particle scheduling and streaming adapters have explicit fidelity limits. See [FIDELITY-GAPS.md](FIDELITY-GAPS.md). Functional validation and the final acceptance decision are recorded in [VALIDATION.md](VALIDATION.md); neither reconstruction screenshots nor deterministic host tests establish matched original-game parity.

## Manual testing in Rockport Editor

Build/run `cargo run -p rockport-editor -- --game-root "D:\NFS MW\Need for Speed Most Wanted 2005"` on `feature/rockport-engine`. Navigate using **Go to sector** and inspect these original locations:

| Disk sector | Original storefront position (editor X/Y/Z) |
| --- | --- |
|757|(780.4828,207.5664,-3656.0872)|
|771|(675.9014,207.5664,-3801.7378)|

Use an editable player spawn near the storefront, align it toward the pane, and validate ground residency before Play. The scenario telemetry stores exact admitted BMW start transforms for reproducible approaches. Do not create an authored duplicate on top of the original object. The catalog also exposes the verified breakable archetype for separate authored tests with persistent UUIDs.

1. Start Play and approach the original pane. Inspect its pinned/intact state, original identity, collision profile and effect references.
2. Strike it, then Pause. Confirm the whole intact draw is hidden and six original fragments exist. A qualifying fragment landing can show the original glass/dust particles; no source-marker fallback burst is expected.
3. Use neutral Step to advance exactly one tick, Resume, and observe fragment motion and effect expiry. Master Volume applies to the mixed original shatter playback; native positional attenuation is not claimed.
4. Look away after fragment draws are ready to exercise the8-second conditional invisible cleanup. Pausing must not consume this simulation countdown.
5. Leave and revisit the sector, then Stop and start a new Play session. Stop must restore the original intact placement and discard temporary effects, while document bytes and Undo/Redo history remain unchanged.
6. Recheck cones/pylons at high speed and static walls separately. A later roadside wall contact is not evidence of glass-induced yaw; consult per-contact telemetry.

For deterministic reproduction, set `NFS_MW_ROOT` and run `cargo run -p rockport-runtime --example m63_destruction_scenarios -- OUTPUT_NEW_DIR 757 60 0 1 --capture`. The harness uses actual installed geometry and the full BMW Drive step. It does not remove CARP triangles or claim synchronized original-game playback.

Evidence: [original routines](ORIGINAL-ROUTINES.md), [inventory](DESTRUCTIBLE-INVENTORY.md), [states](DESTRUCTION-STATES.md), [debris](DEBRIS.md), [audio](AUDIO.md), [particles](PARTICLES.md), [streaming](STREAMING.md).
