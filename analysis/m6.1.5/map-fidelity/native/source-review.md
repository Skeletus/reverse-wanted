# Final read-only native integration review

Reviewed `crates/nfsmw-formats/src/world_visibility.rs`, `crates/nfsmw-drive/src/streaming.rs` and `Drive::stream_tick` after camera-based selection, retained history and nearest fallback updates. No source edits or tests were performed by this review; the parent owns build/test validation.

No serious new correctness or safety regression was identified in this scope.

Confirmed against native731e70/72ca00/731870:

- Variable row lengths, signed-byte range checks, polygon linkage and active scene counts match installed metadata. Negative scene IDs are skipped.
- Visibility uses `camera_eye` converted to original XY `[x,-z]`; residency and contact planning continue to use vehicle position.
- Containment uses inclusive bounds then strict parity without the former extra edge tolerance. Successful-region history preserves list MRU ordering and cannot exceed435 unique IDs.
- Nearest fallback is restricted to original primary polygons and uses finite-segment distance strictly below0.1 linear world units.
- Global2600..2699 visibility is added only when a list is selected. No-list fallback uses remainder<10.
- Actual scenery headers resolve IDs to disk owners; no arithmetic normalization is substituted.
- Decoded work still passes count/byte admission checks, obsolete loads are discarded, and pending GPU publication bounds further production.

Two narrow residual fidelity differences remain:

1. `tick_with_view` promotes every selected region, including nearest-fallback results. Native72ca00 promotes only containment results, returning fallback rows without moving their list node.
2. Primary fallback polygons use sorted distance/ID selection without native729b20's separate polygon MRU history. Native returns the first containing primary polygon immediately and promotes it; lower-ID ties apply when comparing outside distances. Current behavior can differ when multiple primary polygons contain a point that has no containing linked visibility list.

Neither residual was exercised by the379 ground candidates or3628 route positions: every audited position had exactly one containing linked selector and required no nearest fallback. They should be retained as precision limitations rather than claimed native equivalence. Rust f32 versus original x87 arithmetic can also differ at exact boundaries.

## Residency policy deliberately remains independent

The planner merges car and lookahead visibility with current camera visibility, allows spatially near road-region owners for contact continuity, ranks road packages before scenery backgrounds, retains resident contact neighbors and enforces existing resource budgets. This is a bounded reconstruction policy, not recovered native scheduling. In particular:

- A listed scene is eligible, not guaranteed resident: distance and budget can still omit it.
- Road-priority ranking may defer listed distant/background scenes; complete visible-list residency cannot be inferred from selector correctness.
- No-selector planning permits the spatial fallback pool, while drawing remains visibility-filtered.
- Disk1877's ground candidate demonstrates why collision ownership must not be reduced to the current visible-scene list.

Rendered captures, continuous driving and resource measurements remain necessary to validate actual residency and publication. This source review does not replace those checks or claim complete rendering/LOD parity.
