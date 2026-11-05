# Collision inspection

The editor toolbar's **Collisions** checkbox opens read-only inspection. It does
not change collision participation, the document, simulation speed, or residency.
Edit Mode queries published collision geometry near the camera. Play queries the
isolated runtime near the vehicle; Pause preserves its last contact manifold.
The contact count describes contacts generated in the last physics tick,
including impact events; it is not an independently maintained overlap count.

- **Geometry** draws original collision candidates, independent of visual meshes.
- **Contacts / normals** draws contact points, one-metre normals, and red
  penetration segments. The contact selector reports source sector, resource,
  triangle, material key, point, normal, relative velocity and impulses.
- **Bounds / chassis proxy** draws triangle AABBs, the provisional oriented
  strip-contact bounds (magenta), and the native BMW wall-query compound
  primitives (green boxes and sphere rings) from the vehicle adapter. The
  wall-only primitive set does not imply that those spheres query road support.
- Radius is 2–80 m; at most 2,000 nearby triangles are drawn. The panel reports
  the uncapped nearby count, displayed count and inspection-query time. This time
  measures the debug snapshot, **not** the physics query/solver benchmark.
- The material inventory groups displayed faces by source. Orange means a
  verified original wall rectangle; cyan means a near-horizontal original strip;
  blue means a steep strip. Strip orientation is a support hint, not a recovered
  road classification or physical exclusion rule. Contacts identify wall/strip
  source and, for authored colliders, their persistent document UUID.

The egui overlays intentionally draw through surfaces; there is no depth test.
Edges with an endpoint behind the camera are omitted. These are diagnostic
display limits, not omitted collision surfaces. Unsupported resources are not
invented for the overlay. No source-code edits are needed to toggle inspection.

Manual procedure: start Play, enable Collisions and Bounds, approach a wall,
Pause, select a contact, inspect its material/provenance and impulse, then Step
one 1/120 tick to observe the new manifold. Resume and slide along the wall.
Stop returns to the document and camera query; no runtime state is saved into
the document.

For scripted GPU inspection, pass `--collision-inspection` together with the
existing `--tunnel-capture NEW_OUTPUT_DIRECTORY` and optional `--capture-sector`,
`--capture-eye X Y Z`, `--capture-yaw`, `--capture-away-sector` arguments. The
capture additionally writes `gizmo-collision-inspection.png` using the real
world viewport and the same inspection painter. This capture is Edit Mode
geometry inspection, **not** proof of Play collision response or physical input.
The existing H8 capture remains unchanged without the new switch.
