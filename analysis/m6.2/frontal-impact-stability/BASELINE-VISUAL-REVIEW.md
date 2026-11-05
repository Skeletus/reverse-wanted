# Baseline visual review

The retained `before/gpu/` run used the first fixture version: initial speed
180 km/h, but a wall eight metres from the vehicle's ground origin. The native
drivetrain reduced approach speed to approximately **155.5 km/h** before impact
tick 14. Do not label that run an exact 180 km/h contact.

Viewed the actual preimpact, impact, +12, +60 and +120 tick GPU frames. The BMW
and yellow synthetic wall are visible from the same fixed oblique observer.
The car stops and rotates slightly away from its initially perpendicular heading.
Telemetry confirms first-impact yaw rate -2.745 rad/s, first-impact angular
impulse Y -14,461.288 N·m·s, and final yaw -0.17920 rad (about -10.27 degrees).
The distant initial camera makes the change less conspicuous than the telemetry;
it does not invalidate the recorded simulated poses.

The refined fixture places the wall only 0.05 m beyond the nearest forward
native primitive and uses a tighter fixed observer. Its outputs are kept in
separate directories (`gpu-180`) and require matching before/after solver runs.
No old image or telemetry file is overwritten by this refinement.
