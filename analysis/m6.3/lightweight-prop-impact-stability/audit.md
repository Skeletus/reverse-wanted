# Independent coupling audit

This is the intermediate base-solver audit. The subsequent derived RBVehicle
trace in [native/FINDINGS.md](native/FINDINGS.md) established the cone-specific
vehicle-unaffected Boolean. Collision inertia remains relevant to two-way
controls, but is not by itself the final supported-cone correction.

The final implementation was additionally reviewed: the explicit Unaffected
policy retains BMW point velocity, omits BMW response degrees of freedom, skips
its impulse and public-state writeback, and preserves TwoWay as the generic
default. Asset pin/Boolean guards and runtime creation/reset propagation were
checked. No actionable implementation issue remained after overflow validation
was added to the collision-inertia configuration.

Scope: read-only inspection of the pre-fix `dynamic_props.rs` host adapter and retained executable exports. No original-game execution was observed in this audit.

## What the host actually does

- `step` sorts stable prop IDs, rejects both entries of a duplicated ID, and selects the earliest compound-child collision per prop. One normal impulse is applied per unique prop in a tick. A later tick may legitimately create another contact; there is no persistent-contact cache.
- Vehicle-to-prop friction is absent. The world solver's friction applies to the prop against world geometry, not directly to the BMW/prop pair.
- Normal impulses use ordinary two-body reduced effective mass, including both COM lever arms and inverse inertia tensors. Equal/opposite linear impulses are applied. The sign convention is internally consistent: the normal points from BMW to prop, closing contact speed is negative.
- `Pose::com` follows the same origin-plus-rotated-local-COM convention as M6.2 and the native integrator. The native matrix transform and the quaternion rotation agree for this convention. No direct COM sign or mass reciprocal error was identified.
- The original cone/pylon mass remains 100. Full contact response with that mass and a roughly one-meter lateral lever can produce substantial yaw even when the impulse is passive and the vehicle loses only a small percentage of speed. Symmetry and conservation tests alone do not prove the original game uses unscaled body inertia for contact response.

## Confirmed missing separation: contact inertia versus integration inertia

Independently checked against retained exports from executable SHA256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`:

1. `analysis/m6.3/native-owner/exports/0x6982a0.txt`: body-spec layout `+30/+34/+38` is copied to temporary contact-body `+bc/+c0/+c4`.
2. `analysis/m6.3/native-owner/exports/0x488f70.txt`: `0x489023`, `0x489040`, `0x489050` multiply temporary local inertia `+80/+84/+88` by those three coefficients. `0x48905a` invokes `0x486bd0`; the second body follows the symmetric sequence ending at `0x4890cc`.
3. `analysis/m6.2/frontal-impact-stability/native-leaves/0x486bd0.txt`: reciprocates that supplied local inertia and rotates the resulting inverse tensor. This is the same mathematical construction used by the native integrator, but receives the collision-scaled local inertia here.
4. `analysis/m6.2/frontal-impact-stability/native-leaves/0x486da0.txt`: computes linear delta as impulse times contact inverse mass; computes angular delta as the supplied tensor applied to lever cross impulse. The tensor affects the actual angular response, not merely a diagnostic value.
5. `0x488f70` adds the accumulated angular deltas directly to contact `+a4/+a8/+ac`. `analysis/m6.2/native/contact/0x698650.txt` then copies the solved angular velocities directly to pooled body state `+30/+34/+38` (`0x698be1..0x698c15` and `0x698c5d..0x698c91`). These writebacks contain no inverse compensation/unscaling operation.

The evidence agent separately establishes the installed body-spec values and their racer/smackable reachability. This audit corroborates the consumer semantics: the host should keep integration inertia intact and use a distinct contact tensor. Using that tensor consistently in both the host effective-mass denominator and angular impulse application is mathematically coherent. Changing only the final BMW yaw delta would not be consistent with the host solver.

The native solver uses iterative impulse construction and coefficients beyond the host's single closed-form zero-restitution impulse. Porting the collision inertia policy does not establish full solver parity.

## Secondary approximations, not demonstrated primary causes

The host computes time-of-impact lever arms at interpolated poses but uses end-of-tick velocities and inertia for solving. It precomputes all candidate hits on the original trajectories, even when earlier impulses change velocity. Prop/world response is solved before the BMW/prop response, followed by a rewind and post-contact advance. These can affect rotating or simultaneous/repeated contacts. They do not explain a first straight-line strike with unchanged orientation as directly as the missing native contact inertia does. They should not be changed speculatively in this targeted fix.

Actual-world comparisons must retain a props-disabled control and static-contact telemetry: nearby curbs/walls can destabilize the BMW independently of a visible cone. Isolated body scenarios establish coupling behavior, not citywide static/dynamic classification or original-game parity.
