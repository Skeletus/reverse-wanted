# Barrel follow-up validation

The current installed export admits **2,147 placements / 43 registered pairs**. All 415 water/crash barrels and 78 independently verified no-controller single-box placements are included, plus 141 compound tire piles. Source assets remain read-only; original-game parity remains unmeasured.

- Asset resource tests: 23 passed including the exact barrel hierarchy guards, native fragment collision channels / 13 and 7 terrain probes, water emitter/texture decoding and mutation rejection.
- `m63_barrels`: both installed tests passed. 24 controlled actual-BMW approaches cover 5/20/60/120 km/h, centered/lateral/oblique contacts, original source pose admission, once-only pin release, source hiding, 2 Crash fragments / 0 Water fragments, finite motion, reset and 180-clock-unit reload handling.
- The same suite passed authored Testing Grounds driving for both models through Catalog/document/project/GPU-ready admission, actual BMW throttle impacts, target/BMW reset and unchanged document bytes.
- Original transforms and sector admission are checked, but the controlled impact fixture rebases the objects. Driving impacts on the actual Rockport roads at the original placements have not yet been validated; neither these tests nor the authored lane prove that case.
- `BARREL-IMPACTS.json`: 250 source contacts and 12 releases across 24 cases; 12 Crash fragment uploads total; both models emitted original water particles (peak 38 quads). Slower cases stayed pinned. Maximum recorded BMW yaw rates were 0.22296193 rad/s for Water and 0.12926756 rad/s for Crash across these controlled approaches. No native reference measurements exist for these numbers.
- `followup/barrel-captures/`: six actual GPU captures validate original intact models, separate lid/body meshes and original water effect textures/materials. Authored display positions/effect origin are explicit in evidence.json; these images are not impact trajectories or original-game captures.
- The final expanded movable sweep: **360/360 cases contacted across 40 resource pairs**, 10,741 contacts, zero BMW feedback for vehicle-unaffected profiles and conserved two-way pair impulses. This includes the original tire-pile compound collider and excludes pinned barrels, which have their separate 24-case fixture. `followup/IMPACT-SUMMARY-FINAL.json` is authoritative; the earlier 351-case report predates tire-pile admission.
- Audio: three focused tests passed, covering the original severity threshold/curve, fixed-recipient mass selection, original low/high impact descriptors and separate water-release descriptors, reset and finite nonzero offline PCM. See `BARREL-AUDIO.md` and `barrel-audio/compiled-tests.log`. This is not an original-game recording or a physical-speaker listening test.
- Tire-pile asset test passed: all 141 original placements, four admitted child boxes and 32 terrain probes; malformed flags/point indices/truncated tails rejected.
- Updated serialized inventory integrity passed for 17,126 identities and 77,783 placements. Four Python integrity regression tests passed. The initial `python -m unittest tools/...` invocation failed import-path discovery; the direct `python tools/test_m63_full_prop_coverage.py` command passed.

The fresh full workspace run passed **455 tests across 35 suites, zero failures and zero ignored**, including installed-asset tests (`followup/workspace-barrels-tires.log`). The fresh CSV export confirms 2,147 placements / 43 pairs, including all 141 tire piles. Regenerated JSON inventory verification and all four Python integrity regression tests passed (`followup/audit-complete.log`). Strict all-target Clippy with `-D warnings`, formatting and a fresh workspace build passed (`followup/clippy-barrels-tires.log`, `format-barrels-tires.log`, `build-barrels-tires.log`).

The rebuilt editor smoke passed 306 frames: Cancel preparation / Play / Pause / 100 exact neutral Steps / Resume / Stop, with unchanged document bytes. `followup/editor-smoke/viewport.png` was visually inspected and shows the original Rockport streetscape; this is an editor lifecycle/render check, not a barrel-road impact or original-game comparison. Earlier results below remain historical evidence and do not substitute for checks on the barrel changes.

# Earlier full-catalog validation (retained baseline)

These checks validate reconstruction behavior and accounting. They do not establish
matched original-game fidelity. No original-game recording was treated as measured
ground truth in this pass.

## Completed discovery and rendering checks

- Fresh original scenery census: 720 directory entries, 947 scenery containers,
  17,126 identities and 77,783 placements. Exact registration joins: 13,484/13,484.
- `m63_render_audit`: all 605 streaming sectors decoded successfully, one scene at
  a time. 66,410 original placements constructed CPU draws; all 13,484 registered
  placements are among them. Largest scene payload: 43,217,436 bytes. This is not
  a measurement of total process/GPU residency or shader fidelity.
- `m63_full_prop_coverage.py --verify`: serialized identity/count/reference and
  summary consistency checks. Four synthetic audit-integrity regression cases
  cover missing, duplicate, dangling and unknown-status handling.
- Full metadata gallery installed test: 17,126 identities, metadata-only discovery,
  at most 40 starter gallery objects, water/crash/yellow asset previews, cone solver
  contact, reset, document save/reopen. Initial run exposed a large texture-pack
  discovery limit; header-only metadata scanning fixed it before the successful run.
  Follow-up metadata checks also preserve 27 original duplicate collision keys
  rather than rejecting the entire catalog. The final suite includes exact water
  mass/release/collision identity assertions and duplicate-key regression coverage.
- Five fresh bounded Ghidra exports retain loader, class registration, model-key,
  pin setup and detached-event assembly. REA verified target identity; its function
  analysis timed out and is not counted as successful decompilation evidence.
- Format follow-up: all 274 VPAK entries frame correctly, gameplay JDLZ equals the
  installed uncompressed carrier, and all 80 MemoryFile members match complete
  installed payloads or exact prefixes. See FORMAT-BOUNDARIES.md.

## Impact methodology

`m63_prop_stability --after --full-catalog` enumerates admitted original resource
pairs, uses the installed BMW chassis/compound collision, and tests 20/60/120 km/h
with centered, lateral and oblique contacts. It is a force-free pair-coupling
diagnostic at 120 Hz: no gravity, road/tire forces or original-world placement claim.
The final fixture aligns collision centers vertically to make small scraps and
high-pivot objects contact the chassis. Original-world transforms are unchanged.

The first 234-case sweep had 36 misses across four shapes due to diagnostic vertical
alignment. `movable-impacts.json` preserves that result; those misses are not counted
as successful validation. A second 306-case sweep contacted all 34 movable pairs
but had three oblique bridge-gate misses because its initial clearance used the
unrotated box depth. The final fixture projects the rotated box extent along the
approach direction. `movable-impacts-final.json` and `IMPACT-SUMMARY.json` are the
authoritative coupling results: **306/306 cases contacted, across 34 movable pairs,
with 9,185 contact events and zero missed cases**. The report checks finite trajectories,
actual contact/displacement for every sampled resource, zero BMW yaw/speed/impulse
feedback for vehicle-unaffected profiles, and conserved two-way pair impulses.
All those checks passed. These are solver diagnostics, not matched native measurements.

Per-resource installed runtime tests additionally verify original pose/rotation,
body admission, response mode, reset and release/reload of sector residency.
Two-way synthetic tests check finite behavior and momentum/passivity separately.
Storefront tests continue to exercise its original six-fragment/effect path.

## Build and editor checks

The final combined `cargo test --workspace -- --include-ignored` passed **441 tests,
zero failures and zero ignored tests across 34 suites**, including the installed
original assets and complete Testing Grounds catalog. Strict all-target Clippy
passed with `-D warnings`. An earlier installed run exposed the catalog's
duplicate-key rejection; its retained failure log is historical and the final
combined suite passed with the corrected implementation.
`cargo fmt --all -- --check` and a fresh `cargo build --workspace` also passed.
After correcting only the standalone capture fixture's scene bounds, its fresh
build/run, formatting and strict all-target Clippy passed again.

The fresh editor smoke passed cancellation, Play, Pause, 100 exact neutral Steps,
Resume and Stop with unchanged document bytes. Captures `editor-smoke/viewport.png`
and `editor-smoke/play-paused.png` show actual reconstructed Rockport rendering.
The latter was visually inspected. This automated smoke is not manual input/audio
acceptance or an original-game comparison.

All three `catalog-captures-local/*.png` images were visually inspected: the
original WaterBarrel and CrashBarrel meshes and the separate YellowBarrier render
with their recovered textures. Earlier `catalog-captures/` images are retained
as failed fixture evidence: the large floor inflated the near clipping plane,
clipping WaterBarrel entirely and part of CrashBarrel. Local capture scene bounds
correct this without changing world resources, transforms or production rendering.

## Reproduction

```powershell
$env:NFS_MW_ROOT = 'D:\NFS MW\Need for Speed Most Wanted 2005'
cargo test --workspace -- --include-ignored
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
cargo build --workspace
```

Diagnostic outputs use fresh paths to preserve prior runs. `m63_catalog_capture`
captures original assets in an authored preview scene; those images are not original
game captures. Full-world manual category-by-category impacts, native audiovisual
comparison and exhaustive original lifecycle measurements remain outstanding.
