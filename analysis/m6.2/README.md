# M6.2 static-world collision reconstruction

Implemented and validated on `feature/rockport-engine`, 2026-10-31. Original installation
is read-only. H8 acceptance comes from the user; its historical report predates
that acceptance. No original-game collision parity is claimed.

Follow-up: [high-speed frontal-impact stability correction](frontal-impact-stability/RESULTS.md)
supersedes the initial solver response and records matched before/after captures,
297 workspace tests and 57 installed-asset tests. The initial milestone evidence
below remains retained as historical baseline.

## Implementation

- [Pre-code audit and implementation map](IMPLEMENTATION-MAP.md).
- [Executable findings and asset census](native/README.md). CARP's previously
  unsupported second model region is a finite wall-rectangle resource, verified
  through 7844f0 and 772da0. All 720 directory sections decode; 45,815 walls and
  243,429 strip triangles. Event groups remain retained in decoded data; only
  the verified inactive-event group zero participates in chassis queries.
- `nfsmw-vehicle::CollisionWorld` has a distinct physical index. Visual meshes
  remain camera/picking geometry and cannot silently become chassis colliders.
  Immutable sector views reuse 8 m XZ grids, reject unrelated Y bounds, and
  deduplicate exact shared faces. A swept query includes chassis radius and
  potential redirected remaining travel. No entire-map scan occurs per tick.
- `static_collision.rs` implements provisional swept oriented-box/finite-triangle
  SAT, analytic sphere/finite-face/edge/vertex sweeps and shared compound contact
  manifolds. The actual BMW wall-query union is decoded from GLOBALB: two boxes
  and six spheres, including original local transforms and float sphere radii.
  Native BMW extents, mass, world inertia and
  COM feed accumulated normal and tangent impulses. Off-center impulses update
  angular velocity. Split penetration correction does not inject velocity.
  Engine, transmission, tire and suspension force equations are unchanged.
- Original strip surfaces also enter the host body adapter (all orientations,
  without a curb-height exclusion). This chassis use is provisional: the recovered
  wheel-query strip mask does not prove the complete original chassis selector.
  Original wall rectangles are independently verified obstacle resources.
- Native integration runs first; contact response replaces the former body-hit
  rollback/zero-velocity branch. Unloaded geographic-boundary handling remains
  separately identified by `boundary_blocked`. It is not collision response.
- Session-owned authored collision resources survive streamed-world replacement;
  Stop drops them. Play and standalone use identical project preparation.
  [Authored collider contract](AUTHORED-COLLIDERS.md).
- [Editor inspection and capture controls](EDITOR-INSPECTION.md). Debug drawing
  never changes collision participation. Contact records retain source IDs,
  original material keys and optional persistent document UUIDs.

## Evidence categories

**Recovered original and implemented:** CARP strip coordinates/transforms/materials;
wall-record endpoints, world-vertical rectangle construction, original material
lookup; inactive-event activation gate; BMW's two-box/six-sphere wall-query union
and existing parent body bounds/mass/inertia. Native disk-object `co` tables are
empty in the complete inspected Rockport stream and global assets.

**Provisional host behavior:** parent-box strip contacts, spatial grid, triangle SAT,
angular subdivision, manifold clipping and impulse iterations; zero restitution,
friction 0.35, 1 mm contact skin. These values are isolated solver policy, never
presented as original coefficients. Two-sided contact does not reproduce native
wall flag-dependent facing. BMW child4's separately registered extra mesh and
runtime dynamic object registries are outside this implemented static path.

**Synthetic validation:** solver contact/impulse/CCD tests, spatial-boundary and
height rejection tests, authored-transform/identity contracts. These do not prove
original-world coverage or gameplay parity.

**Original assets:** [isolated-body scenarios](validation/README.md), complete
asset inventory and existing installed regression tests. Representative sector
numbers are not asserted to be district names without geographic evidence.

**Original execution comparison:** none. Static disassembly and original assets
are not matched original-game driving measurements.

## Validation status

See [final results, coverage and performance](RESULTS.md): 294 ordinary workspace
tests and 57 installed-asset tests passed; full workspace clippy passed with
warnings denied. Original-world evidence includes 36 isolated-body cases, nine
full BMW contact scenarios, four repaired-tunnel direction runs, five streamed
road-feature traces, and actual editor GPU captures. Final no-contact accelerate,
brake and steer traces match the retained H0 executable byte-for-byte.

The supported static path is functional; exhaustive full-city manual acceptance
and matched original-game impact measurements remain outstanding. Read the
[fidelity boundaries](FIDELITY-GAPS.md) before treating these results as coverage
of conditional event barriers, runtime props, or every street. Historical failed
runs remain preserved and are distinguished in [validation notes](VALIDATION-NOTES.md).
