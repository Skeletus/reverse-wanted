# M6.2 implementation map (pre-code audit)

2026-10-31. Branch `feature/rockport-engine`; initial tracked/untracked status clean.
H8 is accepted per the user's current instruction (older H8 report predates acceptance).

| Subsystem | Existing implementation | M6.2 work |
|---|---|---|
| Original assets | `nfsmw-formats/collision.rs` decodes CARP triangle strips, inverse instance transforms, material keys and flags; convex records counted only | Recover obstacle selection and convex layout; retain provenance and unsupported diagnostics |
| Ground | `rockport-world/ground_world.rs` feeds original non-flag8 triangles and material profiles to M6.1 | Preserve wheel query ordering, original normal construction, material fallback and suspension |
| Chassis | `CollisionWorld::body_hit` uses three spheres against render triangles, ignores original support, skips low/near-horizontal faces | Replace active native path with oriented chassis contacts against verified collision resources |
| Response | `native_playable::native_substep` restores prior body and zeros velocities on overlap | Isolated contact impulse solver using existing mass, world inertia, COM and angular velocity; retain unloaded-geography handling separately |
| Spatial queries | 8 m XZ cell grid per immutable sector; Arc composite residency | Reuse grid, bounded swept bounds, vertical rejection, deterministic deduplication; no full world scan |
| Streaming | `rockport-world/streaming.rs`, 42 packages/384 MiB, GPU publication; distinct editor policy | Preserve policies and Play ownership; verify swept query residency and revisit behavior |
| Body dimensions | M5 decoded BMW half-extents and inertia; native body transform/COM already integrated | Carry validated extents to collision adapter; oriented bounds provisional unless native volume confirmed |
| Editor documents | Optional version-1 StaticCollider, currently acknowledgement diagnostic, no execution | Admit only validated supported geometry; same preparation for Play/standalone; retain identities |
| Simulation | isolated Bevy schedule in runtime session, exact 1/120 step | Core solver remains in vehicle/world; Pause/Edit do not tick |
| Inspection | native wheel telemetry, editor gizmos; no chassis manifold UI | Expose geometry/provenance, contacts/normals/penetration/impulses independently of participation |
| Validation | H8 and M6.1 tests, original tunnel asset tests and baseline artifacts | Mathematical tests plus original-world scenarios, tunnel traversal, baseline comparison and cost measurements |

The existing render-obstacle path is not original collision metadata. Camera segment
queries currently include those visual triangles; preserve their separate purpose.
Do not infer collision participation from rendered mesh names. No changes to torque,
transmission, tires, suspension force equations, or repaired visual assets are planned.

Native investigation owns `native/`; new host algorithms must be explicitly labeled
provisional. Unsupported convex assets, unmatched executable behavior, untested GPU
or driving scenarios remain gaps, never parity claims.
