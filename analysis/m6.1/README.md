# M6.1 ground contact: implemented scope and remaining acceptance work

**Completion-pass status, 2026-10-18:** the finite-support adapter now removes phantom plane support on query misses, and ten controlled synthetic slope/curb-top/airborne/landing contracts pass. Flat-road telemetry is byte-identical before/after; jump and repeated-drop cases regain sustained four-wheel support. Read the [updated coverage matrix](VALIDATION-COVERAGE.md), [completion results](completion/RESULTS.md), [per-case checks](completion/after-validation.json), and [corrected native contact/landing evidence](completion/native/CONTACT-LANDING-AUDIT.md). Native cache invalidation/selection fidelity and original-game measurements remain unresolved; this is not a declaration of full M6.1 parity. The sections below retain the first-pass implementation and historical results.

Original CARP collision strips and their surface collection keys now feed the playable BMW's existing M5 suspension/tire/rigid-body force path. This is a bounded reconstruction, **not completed original-game parity or full M6.1 acceptance**. Native convex collision, exact query traversal/precedence, controlled Rockport curb/jump/landing comparisons and matched original measurements remain open.

## Deliverables

1. [Pre-change audit](AUDIT.md): recovered kernels, approximations, disconnected dependencies and reusable native addresses. Written before physics changes.
2. [Executable evidence ledger](NATIVE.md): addresses, call chains and limits; [target identity](target-identity.json). Bounded Ghidra exports accompany this directory. REA verified/opened the target; focused Ghidra scripts performed deep recovery without default broad auto-analysis.
3. [Collision/material findings](ASSETS.md): CARP `CDat`/`CGrd`/`CGcn`, sector `ca` models/`ci` instances, strip decoder, inverse instance transforms and material keys. The separate34159 height resource is not substituted for wheel collision.
4. Integration: `nfsmw-formats/src/collision.rs`, `nfsmw-drive/src/ground_world.rs`, `ground_materials.rs`, sector loader/streaming connection, and `nfsmw-vehicle/src/native_ground.rs` plus the existing playable adapter. No render-road fallback supplies wheel support in the playable original-sector path. Empty collision-strip sectors remain without fabricated support. Existing rendered obstacles still serve the provisional chassis and camera queries.
5. [Validation coverage](VALIDATION-COVERAGE.md), [scenario results](scenarios/RESULTS.txt), six per-wheel CSV traces and native-triangle survey. [Telemetry analysis](TELEMETRY.md) distinguishes observed transitions from controlled fixtures.
6. Before/after playable GPU captures: [before](before/01-initial.png), [after](after/01-initial.png), acceleration [before](before/02-accelerate.png)/[after](after/02-accelerate.png). Seven scripted states per build; these are Rust captures, not an original-game comparison. Additional scenario captures show actual simulated original-asset states.
7. Regression logs: `regression-tests.log`, `original-handling-tests.log`, `clippy.log`; formats parser validation is recorded in ASSETS.md. Synthetic force tests exercise partial/full contact loss, gravity/free orientation, one-time landing angular response, stepped/sloped surfaces, per-wheel grass coefficients, retained-plane behavior and finite drops at60/120/240Hz.
8. Unresolved behavior is listed below and in the coverage matrix; no acceptance claim is based on Rust-only tests.

## Behavior changed

Wheel support now comes from original packed collision geometry rather than `TRN_` rendered triangles. Sector141 supplies330 collision-strip triangles and three surface keys. Across the unchanged174-sector Rosewood allowlist the parser decoded107198 triangles in137 populated sectors, with zero parsing failures. It reports17539 unsupported convex records across that inventory (45 in141); this is a substantive limitation.

Per-wheel material profiles are read from original VPAK layouts using the collision collection key. Selection/refresh and clamped hold-timer decrement follow66a4b0/66a460. Failed collection lookup uses the recovered90a4d09a fallback, not invented friction. Previous-step surface inputs remain in the earlier drivetrain pass, consistent with native caller ordering.

Geographic residency is now independent of contact: resident-sector XZ bounds replace the legacy requirement that all four yaw-only probes find road within0.7m up/1.5m down. This permits wheel contact loss and vertical free motion. Allowed sector IDs, load/keep radii, residency budget and GPU-ready gating are unchanged. Sector AABBs are still host boundaries, not recovered collision polygons; they broaden traversable space relative to the former road footprint and constrain chassis center.

Recovered point velocity and velocity-dependent query extent are connected, capped by original body half-height. The spatial adapter still chooses the highest containing triangle with a host tolerance. Its750m lower candidate reach comes from the alternate native segment path and is explicitly an adapter choice for ordinary static strips. Exact CGrd traversal, instance/group filters, caching and overlap precedence are not claimed. Triangle bit8 is excluded; ordinary query mask0 does not justify excluding bits1/2.

The existing native spring/damper/anti-roll, tire slip/force, mass/inertia, gravity, rigid-body integration, drivetrain and landing angular response are retained. Native max-penetration correction and prior-plane fallback are observed original operations. **Completion correction, 2026-10-18:** the first implementation misidentified the compression-dependent cache-reuse argument as fallback consent; native fallback consent is separately literal true. See the [corrected ABI and landing audit](completion/native/CONTACT-LANDING-AUDIT.md) and [pre-fix completion gaps](completion/GAP-ANALYSIS.md). A native query miss alone does not prove native wheel loss; any finite-world adapter invalidation remains an explicit host policy, with outer native lifecycle unresolved. No chassis orientation snapping or scripted jump impulse was added in the first implementation.

Telemetry adds fresh-query/retained-plane distinction, plane vertex versus derived vertical contact intersection, signed distance, point velocity and active material key. Scenario CSV includes body quaternion, vertical acceleration and airborne duration. Relative velocity assumes the recovered static world; moving contact bodies remain unsupported.

## Measured results and limits

The selected original2.259-degree road location produced guard-free bounded3-second runs: uphill elevation +0.67392m, downhill -0.48071m. Stationary state settles to zero displacement. All observed ungrounded samples have zero longitudinal/lateral tire force. Initial diagnostic placement has a short free-settle phase and elevated acceleration; this is not calibrated original landing behavior.

Post-settle telemetry adds important qualification: uphill retains all four contacts, but downhill has46 three-contact and137 two-contact samples out of240. It is a mixed surface/contact-loss route, not an isolated smooth downhill experiment. Acceleration crosses material key19db2f1e to35187254 at2.425s front/2.558s rear and back later, with four contacts and no guards. Steering records approximately9.8cm raised-surface transitions before its guard. Those observations establish functioning assignment and geometry variation, not controlled curb or friction parity. No driven post-settle full-airborne event was recorded.

Final automated results:47 drive tests +122 vehicle unit tests +13 force-path integration tests passed;31 unrelated/asset-required tests were ignored by that default command. The three selected installed-asset native handling/profile tests passed separately. Collision parser tests (including all174 original sectors) and strict Clippy passed. Final playable self-test exited0 and regenerated seven after-captures.

Longer4-second slope routes encountered existing obstacle/boundary responses. Their adverse results and a sector-edge image are preserved in `scenarios/earlier-full-route-results.txt` and `earlier-downhill-sector-edge.png`. The steered4-second trace still reports guard intervention. Static captures cannot certify camera jitter absence; camera code/HUD/audio/assets were not changed, and camera obstruction remains on its prior render geometry.

Still open: convex primitives/curb-side impact response, dynamic props, exact native broadphase and retention invalidation lifecycle, complete landing/body impulses, controlled one/two-wheel curb crossings, a reproducible original jump and landing, and matched original-game measurements. Current source does not meet every requested success criterion; it must not be labeled complete M6.1 parity.

## Reproduction

From the repository root, with the installation kept read-only:

```powershell
$env:NFS_MW_ROOT = 'D:\NFS MW\Need for Speed Most Wanted 2005'
cargo test -p nfsmw-vehicle -p nfsmw-drive
cargo test -p nfsmw-drive native_handling::tests -- --include-ignored
cargo test -p nfsmw-formats collision -- --include-ignored --nocapture
cargo clippy -p nfsmw-vehicle -p nfsmw-drive --all-targets -- -D warnings
cargo run -p nfsmw-drive -- --game-root $env:NFS_MW_ROOT --ground-scenarios analysis/m6.1/scenarios
cargo run -p nfsmw-drive -- --game-root $env:NFS_MW_ROOT --no-audio --self-test --capture-dir analysis/m6.1/after
```

Diagnostic pose placement only resets an explicitly selected fixture with zero velocity and the same native configuration; ordinary playable stepping does not call it. No game-installation files were modified. This workspace has no `.git` directory, so no commit or Git diff is available.
