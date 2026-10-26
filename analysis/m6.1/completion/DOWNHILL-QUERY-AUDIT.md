# Single-sector downhill query audit

The 3-second `original-after/original_downhill_candidate.csv` is **not evidence of an original Rockport jump**. The fixture loaded sector141 only. Its road crosses into original collision geometry in existing allowlisted sector143 while still inside sector141's broad visual/geographic AABB.

The diagnostic exporter `crates/nfsmw-formats/examples/m61_contact_geometry.rs` reads the installed game read-only through the existing checked directory/CARP parser and exports sectors141,143,164. Run `cargo run -p nfsmw-formats --example m61_contact_geometry`, then `python tools/analyze_m61_downhill.py`. The latter reconstructs wheel query XZ positions from recorded quaternions and initial known contacts. Its reconstructed valid-anchor XZ error is at most0.000510m; coordinates are offline reconstructions, not additional native instrumentation. Its triangle barycentric predicate matches the current adapter.

All246 post-settle missing wheel queries have **zero containing sector141 triangles**, regardless of vertical reach. Thus these misses are not caused by the upward extent or750m downward cutoff. The first misses are farther from the nearest triangle edge than the measured reconstruction error:

| Wheel | Time(s) | Reconstructed anchor(x,y,z), meters | Nearest141 triangle / XZ distance | Original143 support |
|---|---:|---|---|---|
|0|1.875|(389.42074,164.95507,-2447.84683)|45 /0.02175m|222, height164.77965|
|2|2.258333|(389.43817,164.91122,-2447.76399)|45 /0.01616m|222, height164.77758|
|1|2.350|(393.27411,164.95495,-2447.63500)|25 /0.01405m|259, height164.78064|
|3|2.600|(393.32609,164.89892,-2447.60204)|25 /0.05505m|259, height164.77858|

Every wheel's first failed query has an ordinary original strip surface in143,0.12–0.18m below the wheel anchor. No convex collision is needed to explain those first losses. Across the already-diverged single-sector trace,137/246 failed queries also intersect143 strips. The remaining109 occur later after artificial missing-residency contact loss has changed the trajectory; they do not establish original airborne behavior.

Full per-query evidence and candidate IDs/heights are in `downhill-query-audit.json`, with source vertices in `sector141-vertices.csv`, `sector143-vertices.csv`, and `sector164-vertices.csv`. The original before/after single-sector traces remain unchanged. A separate `--ground-neighbor-scenario` diagnostic uses existing141+143 geometry, bounds, materials and obstacles and statically renders both sectors; this is a bounded resident-neighbor test, not a streaming timing test or map expansion. Its final result is recorded separately in `original-neighbors/`.

Classification: M6.1 validation coverage/residency limitation of the old single-sector fixture. It must not be described as a true road edge, original jump, gravity defect, upward-query defect, or evidence of missing convex geometry. Native outer-cache lifetime fidelity remains independently unresolved.

## Resident141+143 route result (preserved full3seconds)

`original-neighbors/` completed with a real GPU capture. It includes330+304 original triangles and retains both sectors' original bounds/materials and existing render-obstacle selection. No164 residency was added.

After the120-tick settle, all240 driven samples retain some wheel support: grounded-count histogram0..4 is `[0,0,69,89,82]`. There is **no post-settle full airborne episode**, and vertical displacement is-0.211258m instead of-2.168076m in the single-sector fixture. This supports the missing143-residency diagnosis; it does not prove native parity or make the whole route a clean downhill scenario.

The unchanged full route still has52 fresh query misses, all wheel1, beginning at2.566667s. Its reconstructed first anchor is `(395.55238,164.82565,-2446.72909)`. No containing triangle exists at this anchor in any of decoded141,143,164, even ignoring vertical query limits. All52 remaining misses similarly have no candidate across these three sectors. Sector164 therefore does not justify further residency expansion for this route.

At2.583334s the existing render-based chassis obstacle path begins blocking motion:15 collision-guard ticks, zero residency-boundary ticks. These are retained adverse results; the route was not shortened or redirected to manufacture a pass. General chassis/convex obstacle behavior belongs to M6.2. The remaining strip-edge contact selection and native cache-fidelity questions stay qualified M6.1 limits; a true original-game jump or curb response cannot be inferred here.

Reproduce the secondary read-only classification with `python tools/analyze_m61_downhill_neighbors.py`; detailed output is `downhill-neighbor-query-audit.json`. The neighbor diagnostic is static residency validation, not proof that the asynchronous playable streamer admits neighbors at the correct times. The existing streaming boundaries, allowlist, budgets and production policy were not changed.
`original_downhill_resident_neighbors-capture.png` was visually inspected: the BMW finishes on the sidewalk beside a brick wall with HUD speed0. The slope-gradient-selected direction is not a verified road-centerline route. This is consistent with the remaining strip-edge queries and obstacle guard; the image is adverse route evidence, not a clean downhill handling or jump comparison.
