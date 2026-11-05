# Dynamic prop physics

`nfsmw-formats::props` decodes bounded original registrations and scenery handles.
`rockport-assets::props` admits the verified cone/pylon subset with original
collision dimensions, center, mass, inertia, gravity and exact render ownership.
`rockport-runtime::props::PropRuntime` owns temporary motion and lifecycle state.
The editor document never receives simulated transforms or velocities.

`nfsmw-vehicle::dynamic_props` is an isolated **provisional host contact adapter**.
It reuses NativeRigidBody integration. Original sources start asleep until a
positive swept BMW contact impulse. Finite box SAT and sphere/box sweeps cover
vehicle child primitives; bounded angular slices approximate rotating sweeps.
Sorted stable IDs and hit fractions order contacts deterministically.

Generic two-way normal impulses use both inverse masses, COM lever arms,
and collision inverse inertia. No velocity launch boost or BMW handling adjustment is
used. Vehicle integration/static response executes first; coupled velocity changes
affect its next integration step. This split ordering is a known approximation,
not a recovered native solver schedule. Native driving force equations are unchanged.

The subsequent [lightweight-prop stability correction](lightweight-prop-impact-stability/README.md)
recovers the derived RBVehicle callback's attribute-gated vehicle-unaffected rule.
All 284 supported placements have field `1f989f01=true` and are unpinned. The BMW
is a moving kinematic participant for these pairs: its contact velocity launches
the prop, but its responding mass/inertia and impulse writeback are omitted.
This is per-archetype native behavior, not a global no-feedback switch or yaw lock.
For two-way pairs the separately recovered dynamic-contact inertia coefficients
`[4,15,3]` participate in both denominator and angular application. Stored driving
inertia, mass and M6.2 static-wall response remain unchanged.

Prop/world contacts reuse M6.2's solver, zero restitution and friction0.35. These
are host coefficients, not recovered prop material values. Original collision
resources remain intact; no guessed nearby CARP triangles are removed. Sleep after
120 supported low-motion ticks is a host policy. Missing residency freezes the
tick while preserving velocity, and is never treated as invented ground.

Rendering retains each supported original draw exactly once, before static
batching. Runtime transforms are deltas from the original base pose with the
explicit body-center offset removed. Untouched sources submit exact identity.
The renderer updates transformed culling bounds and honors hidden lifecycle state.

Unsupported: prop-to-prop response, exact native sleep/damping/restitution,
full-to-simple downgrade parity, narrow rotational enter/exit contacts, and the
native alternative world-contact path for flags40. See validation before treating
the adapter as accepted citywide behavior.
