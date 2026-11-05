# Original-geometry validation scope

Run from the repository root with `NFS_MW_ROOT` pointing to the read-only game
installation:

```powershell
cargo run -p rockport-world --example m62_validate --offline
cargo test -p nfsmw-vehicle static_collision --offline
```

The example loads the original CARP assets through `SectorLoader`, the production
`ground_world::build` classification, and the production bounded static query.
It does not load rendered meshes as physical substitutes. Outputs are
`original-body-results.txt` and `original-body-telemetry.tsv`.
This example deliberately retains the root-bounds OBB fixture for repeatable
geometry/solver regression. The final playable wall path now uses recovered
**two boxes and six spheres**; its runtime validation is separate. Do not label
these OBB-fixture results or timings as validation of the final native compound.
Telemetry uses metres, seconds, radians and impulse N·s; quaternion storage is
`[x,y,z,w]`. `relative_contact_velocity` is the pre-solver world-space body point
velocity. A static surface has zero velocity. Query columns are microseconds,
while percentile summary values are nanoseconds.

## What these checks establish

- Sectors 141, 1957, 551, 1763, 749, 944, 1053 are loaded. Each sector is rebuilt
  with an independent loader and compared exactly. A composite containing the
  same sector twice must produce the identical deduplicated query output.
- For each nonempty sector, the largest eligible vertical original collision
  triangle supplies a reproducible isolated-body impact site. Every nearby
  physical triangle participates; no other surfaces are excluded for the test.
  Cases exercise low/high frontal, rear, side, oblique and sustained acceleration
  into the wall. They record every step/contact. Passing requires finite state,
  actual contacts, and remaining on the initial side of the selected wall.
- The test body uses recovered BMW mass 1300, native-decoded bounds
  `[938,621,2284]`, racer inertia scales `[1,2,1]` and initial COM zero. Source:
  `analysis/m5/rigidbody-findings.md`. The oriented box and impulse policy are
  provisional host behavior, not an assertion about original contact topology.
- Each repaired tunnel checkpoint is swept over a 16 m interval in both
  directions, with the full oriented body at measured road height +0.9 m. All
  physical candidates participate. These tests require zero chassis contacts
  and no missing support samples. They establish geometric clearance on these
  particular centerline intervals, not a complete traversal of either tunnel.
- Query timings include grid collection, 3D bounds filtering and deduplication.
  They exclude solver, asset loading, GPU and complete frame costs.

## Explicit limits

The impact body is isolated: no wheel-ground state, suspension or tire forces
are simulated by this example. Wheel-ground telemetry is therefore unavailable,
not implicitly passing. Initial placement near a selected wall can be airborne;
it is not a certified drivable road spawn. These tests do not validate editor
lifecycle, collision residency admission, dynamic loading during travel, all
districts, original-game restitution, damage, audio, or matched executable motion.
Sector IDs are resource identifiers; named district coverage is not inferred.
Sector 551 has no collision geometry in its own decoded section, so it supplies
an empty-resource/reload check and no positive impact case.

Synthetic tests in `static_collision.rs` separately exercise continuous thin-wall
translation at 2/100/280 m/s, finite elevation rejection, no-contact bit
preservation, off-center angular response, sustained sliding/contact, orientation
symmetry, rotation-only entry, simultaneous corner contacts and repeated impacts,
airborne ceilings and low finite faces. They are mathematical validation, not
original Rockport integration evidence. Additional compound tests verify analytic
sphere face/edge/vertex normals, high-speed sphere sweeps, rotating child offsets,
simultaneous contacts across box seams, and the native-wall versus provisional-
strip shape-selection contract. Thirteen scoped synthetic tests passed after the
compound extension.

`*-initial.*` retains the first original-world run before the final contact-slop
and repeated-event telemetry improvements. Current unsuffixed outputs should be
used for final metrics.
