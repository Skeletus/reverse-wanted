# M6.1 completion: pre-fix gap analysis

Audit date: 2026-10-18 (America/Lima). This records the implementation inspected before completion fixes, not the eventual validation result. Historical M6.1 captures and observed metrics remain unchanged. REA reopened the same speed.exe SHA256 recorded in the [native audit](native/CONTACT-LANDING-AUDIT.md).

## Faults and missing acceptance evidence

1. **Finite road edges can retain infinite support.** Original packed triangles are finite, but the force adapter caches only a plane. A query miss with prior positive compression restores that plane. A horizontal departure from a level platform can remain compressed forever, preventing a genuine edge-induced airborne state. Earlier tests that exhaust retention by vertically lifting the body do not cover this fault.
2. **Caller ABI was mistranslated.** `789cc0` receives literal-true fallback consent from `671530`. Prior compression instead enables the separate contained-triangle cache fast path. Both source consent wiring and historical explanatory prose require correction; the existing native helper fallback algebra is valid.
3. **Controlled geometry transitions were missing.** Previous original-road traces show slopes, material changes and partial contact loss, but do not isolate single/two-wheel curb crossings, full jumps, landing or repeated loss/recovery. The previous coverage matrix explicitly reports these gaps.
4. **Landing contract lacked scenario evidence.** Unloaded tire-force suppression, gravity integration, suspension travel, original maximum penetration correction, and first-contact angular damping already exist. Their presence does not prove stable driven landing/recovery or original-game parity. Do not replace them with new impulses or alter suspension parameters to make a fixture pass.
5. **Original query lifecycle remains incomplete.** Static assembly proves fallback persistence and cache containment are different decisions. Exact outer invalidation, spatial precedence, and original runtime behavior at real seams/gaps remain unresolved.

## Bounded planned correction

Keep native fallback consent literal true and preserve the helper's previous-plane behavior. At the finite-world adapter boundary, invalidate prior contact if the current original-triangle query has no candidate, before force accumulation. This prevents phantom support outside available geometry without adding a retention timer, jump impulse or tuning constant.

This is explicitly a **host policy**, not recovered native miss invalidation. A numerical seam or incomplete collision query can lose support sooner than the original. Retain that limitation even after deterministic contract tests pass. Separate helper tests from world-adapter tests so native fallback and finite-domain policy are not conflated.

Preserve existing original normal generation, surface assignment/hold behavior, suspension and tire kernels, mass/inertia/gravity, drivetrain, audio, camera, HUD, assets and map boundaries. Test real original triangles wherever a controlled route is available; use clearly labeled synthetic top-surface ramps/steps/platforms for remaining contracts.

## Required verification and scope

Record per-wheel validity, compression, normals, forces, body velocity and angular velocity through flat baseline, uphill/downhill, slope transition, one/two-wheel raised support, road edge, partial/full airborne states, landing and repeated recovery. Assert zero tire forces without support and finite stable landing. Compare flat-road results with the pre-change build; retain GPU before/after evidence and regression logs.

M6.1 owns these contact contracts and their reproducibility. Exact native lifecycle, seam continuity and original-game landing measurements remain **M6.1 fidelity uncertainties**, not problems silently moved to M6.2.

M6.2 owns general convex chassis/obstacle response, vertical curb-face impacts, side walls, dynamic props and their contact impulses. Synthetic raised top-surface traversal is useful M6.1 evidence but cannot prove physical curb-face impact fidelity.
