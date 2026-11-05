# Frontal impact inspection and visual evidence method

The collision inspector now reports world center of mass directly from the native
body position plus its rotated local COM offset, visual yaw, yaw rate, and summed
linear/angular contact impulses for the last physics tick. Each contact includes
its first solve COM, angular impulse, position correction and solver iteration
count. Angular impulse is the sum of actual `r × delta_impulse` contributions
recorded by the solver, measured in N·m·s; it is not a torque in N·m.

With **Impulses** enabled, red lines show individual linear impulses, white shows
their net at the COM, and violet shows the net angular-impulse axis. Display scale
is 10,000 N·s or N·m·s per metre, respectively. These are diagnostic vector glyphs,
not additional forces or collision geometry. Pause retains the last tick.
Linear and angular net values sum the solver's exact incremental impulse vectors,
including coalesced contact records. Positive separation is labeled as a predicted
future contact gap, not penetration; orange gap segments join the current feature
to its predicted surface along the contact normal. The per-contact normal-velocity
target is shown separately. Predicted separated contacts do not receive friction.

`m62_frontal_capture` uses the installed BMW, its native suspension and drivetrain,
and the normal runtime `Drive::step`. Its road and wide symmetric wall are explicitly
synthetic. It settles for 240 ticks, then sets one declared initial linear velocity
of 50 m/s (180 km/h) and zero angular velocity. No later poses or velocities are
injected. The wall is 0.05 m beyond the nearest forward native primitive so the
first integration tick reaches it before subsequent drivetrain deceleration.
It retains actual render frames immediately before first impact, on
impact, and 1/4/12/60/120 ticks afterward. A fixed oblique camera is applied only to
the retained render frames, never to simulation state.

Each output contains all 240 simulation ticks in `telemetry.json`, the precise
fixture scope and first impact tick in `SCOPE.txt`, and the captured GPU PNGs.
The initial approach image is an initial condition; the later images are actual
simulated states. This differs from older feature screenshots that reset to
initial camera/vehicle poses after their telemetry runs.

Reproduce with a new output directory under an existing parent:

```powershell
$env:NFS_MW_ROOT = 'D:/NFS MW/Need for Speed Most Wanted 2005'
cargo run -p rockport-runtime --example m62_frontal_capture --offline -- 'analysis/m6.2/frontal-impact-stability/NEW_CAPTURE'
```

Baseline and corrected captures must use the same fixture code with their
respective solver implementations. Any source swap is coordinated separately;
the example does not modify source or original assets. These captures test a
controlled centered impact, not native executable parity or all Rockport walls.
