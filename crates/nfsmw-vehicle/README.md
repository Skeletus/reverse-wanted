# BMW vehicle reconstruction

The original-asset playable loader now enables native contact preparation,
suspension loads, tire slip/grip, per-wheel brake torque, differential torque,
aerodynamics, force/moment accumulation and rigid-body integration. These replace
the previous scalar lateral/yaw model. Verified torque blending, steering split
and mass remain enabled. See [active evidence and adapters](../../analysis/m5/force-path-integration.md).

The original spatial query, native road material IDs, impact response, airborne
branch, upstream keyboard/device input and complete owner lifecycle remain incomplete.
Ordinary automatic decisions and native shift/clutch transitions are active; see
[transmission evidence](../../analysis/m5/automatic-transmission-integration.md).
Native central steering shaping and original per-gear efficiencies are active;
see [manual feedback pass](../../analysis/m5/manual-feedback-pass.md). Tests
and Rust-to-Rust driving traces do not establish original handling parity.

`Vehicle::configure_native_handling` activates this path after the base powertrain
and steering configuration. Unconfigured callers retain the legacy controller
specified below. State exposes world velocity, angular velocity and independent
wheel rotations. `render_body_translation` and `suspension_displacements` provide
the render adapter. The loaded-region guard and reset remain active.

## Legacy controller and shared API

This independent Rust simulation makes the decoded sector driveable. It does not
claim to reproduce the original executable's handling. Caller-provided original
BMW wheel offsets and wheel radius establish the vehicle's dimensions. The optional
`PowertrainConfig` supplies original torque samples, RPM bounds and gear/final-drive
ratios. Remaining force integration, steering, body collision and damping values
are provisional implementation policy.

Coordinates are Y-up with local forward -Z, positive yaw/steering to the left.
`Vehicle::state.position` is a ground reference between the wheel contacts; the
caller supplies the body-to-ground rendering offset. Wheel offset order is front
left, front right, rear left, rear right. The `Config` keeps asymmetric axle
offsets. Call `step` using a fixed 1/120-second accumulator and clear input on
focus loss. The function additionally clamps an individual call to 0.1 seconds
and sanitizes non-finite inputs. Signed throttle supports reverse.

`CollisionWorld::from_surfaces` takes road/terrain support triangles separately
from obstacles. Both use actual transformed scene triangles and an 8-unit XZ
spatial grid. Four downward projected wheel probes select nearby road surfaces;
buildings cannot become support through the obstacle list. Three overlapping
body spheres test closest points on steep triangles. Adaptive movement samples
limit travel to approximately 0.15 units and stop at walls. Losing any wheel's
support stops movement at the loaded-sector boundary; `reset` restores the spawn.
Geometry with cutout foliage or visual-only overlays should be excluded by the
caller. This is a collision proxy from render geometry, not recovered collision
chunks or native destructible-prop behavior.

The engine base-curve rule follows native `0x672fe0`: clamp RPM to `rpm_min` through
`rpm_limit`, then interpolate nine evenly spaced samples using the separate
`rpm_max` endpoint. Native getter `0x691d40` multiplies by 1.3558 for Nm. This matters
for the race BMW: the limiter is 8500 RPM but sample spacing ends at 9500 RPM.
`Vehicle::configure_powertrain` validates these parameters and preserves configured
idle RPM on reset. State telemetry exposes engine RPM and signed gear.

Wheel RPM coupling, launch RPM (idle plus throttle times 2000), automatic shifts
(94% limiter up / 34% down), the limiter torque cut, efficiency, and a 9.5
units/s² acceleration cap remain explicit provisional rules. Torque conversion to
wheel force uses gear ratio, final drive, efficiency and wheel radius. With no
powertrain configuration, the initial provisional acceleration curve is retained.
The playable loader now reads verified mass from pvehicle+0x38 (1300 kg),
supported by the original racer factory/rigid-body initialization chain.

Longitudinal acceleration includes provisional drag and braking. Steering uses a
speed-dependent bicycle model. Pitch/roll follow four wheel heights with a simple
damped interpolation. This currently omits native tire slip, lateral momentum,
airborne dynamics, gravity on slopes, differential and spring forces,
native gearbox/clutch logic, collision restitution and damage. Handbrake is extra
braking, not a validated drift model. Manual game comparison should identify discrepancies for subsequent
native investigation, rather than be interpreted as equivalence by default.

Run `cargo test -p nfsmw-vehicle --offline` for acceleration/braking/reverse,
turning, high-speed wall impact, unsupported boundary/recovery, slopes and invalid
inputs, roof exclusion, asymmetric wheel configuration, handbrake, reversing away
from a wall, identical fixed-tick replay under different render frame pacing,
analytical native torque interpolation and configured shifting/braking/reverse.
