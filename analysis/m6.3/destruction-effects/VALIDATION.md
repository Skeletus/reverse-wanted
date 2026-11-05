# Validation

## Final resumed decision — 2026-11-04

**The storefront subset is implemented and substantially validated, but does not yet meet all M6.3C acceptance criteria.** Historical results below are supplemented by these final checks:

- The interrupted non-incremental Cargo invocation left compilation output but no terminal test result; its process no longer existed. On restart, loading vcvars64 restored link.exe, but the installed MSVC tree lacks its lib directory and msvcrt.lib. Fresh `cargo test --workspace -- --include-ignored` and `cargo build --workspace --all-targets` are **blocked**, not passed. See final-workspace-all.log and final-build.log. No compiler installation or original asset was modified.
- The newest existing test executable for each of 21 targets was run directly with `--include-ignored` and NFS_MW_ROOT set: **431 passed, zero failed, zero ignored**, including 111 runtime tests. final-direct-test-results.json records executable paths, build timestamps, SHA256 hashes, exit statuses and logs. Coverage includes installed resources, simultaneous storefront destruction/reset, marker guards, audio/Master Volume, particles, project preparation, vehicle and streaming contracts. Some artifacts predate the final non-incremental invocation; this is not a successful fresh Cargo workspace build or doc-test run.
- The existing editor executable passed cancellation, Play, Pause, 100 exact neutral Steps, Resume without time debt, Stop and byte-identical document restoration. See editor-smoke-final/editor-smoke.txt and final-editor-smoke.log. Master Volume/mute transitions executed; audio shutdown reported zero errors, deadline overruns and clipped samples. This automated lifecycle/render smoke does not establish hands-on storefront audiovisual acceptance.
- The existing standalone executable passed `--project analysis/rockport-engine/project-fixture --validate-project` with zero required acknowledgements (final-standalone-project.log). This validates loading/preparation for that artifact, not interactive storefront destruction or a freshly rebuilt final standalone executable.
- Both six-frame native-chase-camera captures completed: scenarios/757-native-camera-final and scenarios/771-native-camera-final. Before and tick-012 images were visually reviewed at both placements: intact pane before impact, source removed afterward, original fragments and particle batches visible, BMW no longer near-plane clipped. Sector757 has incomplete distant single-sector background; sector771 includes streamed neighbors. These are offline reconstruction captures, not live editor or original-game recordings.

| Acceptance criterion | Assessment |
| --- | --- |
| 1 Original placements | Met for one archetype at two verified placements. |
| 2 Qualifying impacts | Met within the reconstructed adapter: 30 qualifying and six nonqualifying original-world cases. |
| 3 Geometry/collision transition | Met in supported scenarios; once-only source removal and unchanged static triangle counts. Native thin-sheet narrowphase remains provisional. |
| 4 Original debris | Six original fragment meshes displayed; no invented explosion. |
| 5 Original audio | Scripted shatter mapping implemented/tested. Generic material/debris-landing dispatch and native spatial behavior remain unsupported; complete impact-audio coverage is not established. |
| 6 Original particles | Fragment-local glasstrail1 playback and finite lifetime validated; native scheduling/render parity unclaimed. |
| 7 Cleanup/restoration | Host contracts tested; original fragment persistence across owner-sector unload and measured restoration remain unresolved. Not fully met. |
| 8 Editor/standalone consistency | Separate lifecycle/project checks pass; interactive storefront equivalence and fresh final standalone build remain unverified. |
| 9 Regression protection | Existing-artifact and bit-identical lightweight regressions pass; fresh workspace verification blocked. |
| 10 Validation | 431 existing-artifact tests and 72 storefront scenarios pass; fresh Cargo/doc-test/build checks and hands-on audiovisual acceptance remain outstanding. |

Completion requires restoring the MSVC runtime libraries and rerunning fresh checks, validating the storefront event in editor and standalone, and resolving the lifecycle/audio support boundaries without calling provisional behavior recovered original behavior.

All tests use read-only installed resources. Host reconstruction results are not synchronized original-game comparisons. The accepted cone/pylon policy predates this work; new storefront acceptance is reported separately.

## Baseline

Before implementation:323 workspace tests and63 installed-asset tests passed; strict workspace all-target Clippy passed. See baseline-workspace.log, baseline-installed.log, baseline-clippy.log and baseline-summary.json. The initial dirty tree is preserved in baseline-git-status.txt. Existing unrelated formatting differences were present; no broad formatting rewrite is part of this change.

## Deterministic contracts

Tests cover bounded native registry/sequence/hierarchy decoding, exact source joins and mutated-asset rejection; strict normal-momentum release; source state/action order and missing-marker no-ops; six source-selected original textured fragments; transform rebasing; distinct source/fragment sequences; repeated-contact suppression; actual world/BMW contact bridge; native sound selection and graph progression; paused audio/reset; original particle profiles, deterministic sampling, finite expiry and owner cleanup. Runtime lifecycle tests cover visibility feedback, sector unload/reload, original identity, hidden-state cache and reset. A simultaneous-source test checks separate fragment identities and no duplicated releases.

Installed original geometry tests preserve raw sheet extents separately from the provisional collision box. Existing vehicle tests protect no-contact driving, lightweight feedback policy, static wall/frontal collisions and ground contacts. Full workspace and editor integration results are appended below after execution.

## Original-world scenarios

The scenario harness drives the actual BMW against original storefront placements without removing static CARP triangles or manually dispatching destruction. It records per-contact impulses/release flags, fragment motion, static contact identities, heading and yaw. Matched controls omit only the storefront runtime registration. Capture uses the same original particle material path as gameplay.

Early sector757 runs verified15/15 destructive speed/offset cases at60/120/180/220/250km/h, with one release, six fragment loads and hidden source. The original17,186 static triangles remain unchanged. At60km/h center, peak yaw is0.0150023rad/s versus0.0101602rad/s in its control; heading change is0.004565rad. At250km/h, late larger yaw includes independently recorded static-wall contacts about80m beyond the storefront, so whole-run maxima must not be attributed solely to glass.

The first0.1m/s approach stopped before a2mmgap under neutral braking. It is retained as a no-contact result, not a non-destructive-impact pass. The revised explicitly labeled low-speed fixture starts the settled real BMW primitive0.5mm into the pane and uses the normal Drive contact solver. Its sector757center run records1sourcecontact, no release, no fragments and an intact source (peak yaw0.000123rad/s). Threshold unit tests separately prove the strict150 normal-momentum boundary.

The second placement lies in overlapping sector AABBs. A direct load at its coordinate initially selected757 and lacked ground. Nearby single-sector spawn probes also lacked road support. The revised harness can use the existing full-world streaming pipeline, admitting actual neighboring geometry before aligning to the exact original storefront; production sector selection is unchanged. The full-stream sector77160km/hcenter run now records one release, six fragments and a hidden source, with313,668statictriangles unchanged and peak yaw0.01678965rad/s. Failed setup attempts remain recorded and do not count as successful validation.

Headless scenarios provide no invented renderer visibility acknowledgement. They therefore do not establish invisible retirement timing; that is covered by runtime feedback tests and editor/rendered checks. Offline WAV captures validate original mapped samples/graph, not live spatial audio parity. The75760km/h per-tick physics JSON is exactly identical across all360ticks before and after particle integration.

Initial PNG captures revealed a bounds-scaled diagnostic near plane of9.925682m, clipping the nearby BMW. The capture-only camera uses an explicit0.05m near plane for corrected images; gameplay camera parameters are unchanged. Earlier clipped and failed captures are retained as superseded diagnostics, not final visual evidence.

## Formatting boundary

`cargo fmt --all -- --check` was run and reports differences in pre-existing dense/shared files (including untouched world_visibility.rs, attribute_layout.rs and desktop/driving.rs), plus integration additions in shared files. New M6.3C modules are rustfmt-formatted. No unrelated formatter changes were applied. See final-format.log. This is an explicitly outstanding workspace-wide formatting check, not a pass.

## Final execution results

- Strict `cargo clippy --workspace --all-targets -- -D warnings`: passed (`final-clippy.log`).
- Controlled accepted lightweight regression: passed;120cases reproduce the prior accepted output byte-for-byte, SHA256 `3d8ee6dd75366af627ede3560793c421a5b5f17df709d5502d7f9b5022766061` (`final-lightweight-controlled.json`).
- Full-BMW lightweight original-world and flat-road suites:120runs each passed. Across both suites,14,400 actual-impact/no-prop paired ticks and14,400 far-prop/no-prop paired ticks match complete native body, public state and telemetry bits. See final-lightweight-world.json and final-lightweight-flat.json. Static contacts are retained and explicitly identified.
- Original-world storefront matrix:72runs completed;30/30qualifying cases release once/spawn6/hide,6/6low-speed actual contacts remain intact,36controls have no source contact or debris. Static triangle counts remain unchanged in every case. Maximum active yaw during the first10ticks is0.045938rad/s; before any static body contact it is0.123354rad/s. Sector771's longer high-speed runs encounter ramps/ground body contacts and tumble in both active and control runs (whole-run maxima5.356/6.856rad/s). Those trajectories are not isolated-prop stability evidence. See scenarios/matrix-final-side1/aggregate.json.
- `git diff --check`: passed. New M6.3C module formatting check: passed. Whole-workspace formatting remains the separately recorded limitation above.

Remaining source-frozen test/build/editor results are appended after execution. Earlier scoped successes are not substituted for full-suite results. The initial full-suite attempts hit stale capture-API metadata during a diagnostic fix, then a Windows lock on the actively running example executable. A subsequent cached runtime-test link had unresolved LLVM/internal symbols in unchanged native handling/debug formatting code; validation was restarted with CARGO_INCREMENTAL=0 rather than changing physics code to work around a linker artifact. Those build-only failures are preserved as intermediate-workspace-*.log; the scenario runner now executes a copied binary outside Cargo's target output path.
