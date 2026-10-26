# M3 — driveable BMW M3 GTR in sector 141

Status: **Complete — accepted 2026-10-13 following the user's manual
original-game comparison**. M1 and M2 remain accepted. This is an independent Rust application,
using original installed assets as read-only input. It does not invoke, modify,
inject into or emulate `speed.exe`. No original-game launch is needed for it.

## Play and compare

Launch `Run BMW Free Roam.cmd` at the repository root. The car starts on the road
approaching the accepted cafe intersection. The window title displays speed and
obstacle/boundary feedback.

| Input | Action |
|---|---|
| W / Up | Accelerate; brake first if reversing |
| S / Down | Brake; continue holding to reverse once stopped |
| A / D or Left / Right | Steer |
| Space | Handbrake (currently additional braking) |
| R | Reset car and chase camera to the spawn |
| F12 / P | Capture rendered view and vehicle telemetry |
| Escape | Exit |

Losing focus pauses simulation and clears held input. Only the accepted sector
is loaded: loss of wheel support stops the car at its edge. Reverse or reset to
continue. This is a bounded M3 test area, not M4 whole-map streaming.

For manual comparison against the original race BMW, try acceleration from rest,
braking to a stop, low-speed turns, steering at speed, reversing after an obstacle
impact, and the chase camera's response to turns. Report what feels too fast,
slow, sharp or soft. The current model intentionally does not claim matching
drift, jumps or suspension dynamics. The user completed the manual original-game comparison and accepted M3 after
the corrections below. This is user acceptance of the sector driving milestone,
not quantitative proof of identical native physics.

## Implementation and evidence

- `nfsmw-drive` composes the accepted BMW and Rockport Rust asset loaders.
  They now expose libraries as well as their existing viewer binaries.
- `nfsmw-vehicle` provides fixed-step movement, signed throttle/reverse, braking,
  speed-dependent steering, handbrake braking, wheel-ground probes and collisions.
- Original BMW attributes supply wheelbase 2.73, track 1.82, and tire radius 0.33
  in the established asset units. Original wheel positions are recentered between
  axles for the simulation, and the existing rest pose determines the render lift.
  Rest-pose offsets are not claimed as recovered suspension travel.
- Original engine and transmission attributes supply the nine-sample torque
  curve, RPM bounds, six forward ratios, reverse ratio and final drive. The base
  torque interpolation follows assembly at `0x672fe0`, with the `1.3558`
  conversion observed at `0x691d40`. See `native-findings.md`, retained pseudocode,
  assembly and evidence for the confirmed fields and unresolved behavior.
- The shared renderer uploads static meshes once, then updates per-mesh transform
  uniforms for the car. Wheel spin and front steering animate around original
  attachment centers. Inverse-transpose matrices transform normals.
- Road/terrain support and steep obstacle faces use actual transformed sector
  triangles with a spatial grid. Three overlapping body spheres provide a
  collision proxy. Adaptive substeps prevent high-speed passage through walls.
- The chase camera follows position/heading smoothly and shortens its boom when
  original scene triangles obstruct the view. These camera rules are provisional.
- Native investigation and candidate attribute data are retained separately under
  `analysis/m3`; a candidate field is not silently promoted to a confirmed tuning
  parameter or used to claim original physics equivalence.

## Verification

```powershell
cargo test --offline --workspace
$env:NFS_MW_ROOT = 'D:\NFS MW\Need for Speed Most Wanted 2005'
cargo test --offline --workspace -- --ignored
cargo clippy --offline --workspace --all-targets -- -D warnings
cargo run --offline -p nfsmw-drive -- --game-root $env:NFS_MW_ROOT --validate-sim --capture-dir analysis/m3/powertrain-simulation
cargo run --offline -p nfsmw-drive -- --game-root $env:NFS_MW_ROOT --self-test --capture-dir analysis/m3/powertrain-captures
```

The actual-sector headless check drove more than five world units, accelerated,
braked, turned, stopped at a real scene obstacle and reset to the exact spawn.
`powertrain-simulation/simulation-check.txt` retains measurements. These measurements describe
this implementation only, not observed original-game behavior.

The GPU smoke presents a deterministic 13-second input sequence with seven
captures and per-step telemetry: initial, accelerate, brake, steer, handbrake,
reverse and reset. It runs on the local AMD Vega 8 Vulkan adapter. Screenshots
were visually inspected for car orientation, original livery, steering and scene
placement. Scripted inputs do not establish live OS input verification.

Vehicle tests cover acceleration/braking/reverse, steering, high-speed wall
blocking, backing away from a wall, unsupported sector edges, reset, slopes,
invalid inputs, separating roof obstacles from ground, original wheel dimensions,
and fixed-step determinism across different render frame partitions. Renderer
tests cover held-key aliases and opposed steering, invalid simulation frames,
and normal transforms, alongside previous viewer checks.

Final workspace checks passed: 45 default tests, 11 original-asset tests, and
Clippy with warnings denied. Powertrain tests cover native curve sample values,
shifting/reverse/reset, checked attribute parsing and rejection of nonfinite data.
M1 and M2 initial regression screenshots remain pixel-identical to their accepted
reference captures after the shared renderer changes.

## Explicit limits

The current steering uses a provisional bicycle model. Although base torque and
gear ratios are recovered, launch RPM, automatic shift thresholds, grip cap,
drivetrain efficiency (0.85), drag and braking remain provisional. Mass 1300 kg
is an unconfirmed attribute candidate, not a confirmed native mass interpretation.
There is no recovered differential behavior, native tire slip or lateral momentum,
suspension force solver, gravity-driven airborne
motion, damage, or collision restitution. Pitch and roll follow wheel heights with
damping. Handbrake braking does not constitute original drifting behavior.

Collision uses render geometry rather than decoded native collision chunks.
Foliage billboards and decorative sign meshes are excluded; this also means trees
in those meshes are not solid. Obstacles stop the car rather than reproduce native
impact impulses or destructible objects. M2's approximate materials, lighting and
omitted shadow passes remain unchanged. Police, races, traffic and progression
remain outside scope.

The manual comparison identified corrections recorded below; the user subsequently
accepted the corrected build.

## Manual comparison follow-up — camera and curb crossing

The user supplied screenshots 649 (Rust) and 650 (original game) and reported
that the chase view was too far/high and the car could not cross onto sidewalks.
Acceptance was pending at this stage; the final user confirmation is recorded below.

Camera eye changed from 7.0 behind / 3.0 above ground to 5.5 behind / 1.9 above,
with target height 1.55 and 2.0 forward. Default window is now 1280x720 to match
the reference aspect ratio. These values are a visual fit to the supplied image;
original dynamic camera equivalence is not claimed. Existing smoothing, speed
pullback and obstruction clipping remain.

Inspection confirmed Sidewalk material triangles were already included in the
TRN road meshes used for ground support. The body spheres also collided with
low vertical curb faces before the wheels could climb them. Body collision now
ignores contacts at most 0.35 above current ground, leaving wheel probes to follow
the curb. Tall walls retain collision. This is a provisional clearance policy.
The loaded sector boundary is still enforced; unloaded streets require M4.

Regression coverage includes a 0.25-high curb crossed in both directions,
existing high-speed wall and unsupported-edge tests, and a real original-sector
asphalt-to-sidewalk drive. The asset test reports its exact route in
`curb-asset-test.log`. Updated camera captures are in `camera-curb-fix/`.

## Second manual follow-up — moving chase view and width

The moving reference exposed a remaining defect in the first camera fix: smoothing
absolute eye and target positions introduced roughly speed / 5.5 units of lag
(about 5.3 at 105 km/h), in addition to the explicit speed pullback. The camera now
transports with each vehicle displacement before smoothing its relative viewing
offset. Heading and speed changes remain smoothed, but translation no longer
creates an unbounded speed-dependent distance.

Current visual calibration: base follow distance 5.8; speed pullback smoothly
bounded to 0.45 additional units; height 2.05; target height 1.35, forward offset
2.0; fixed vertical FOV 50 degrees for driving only (M1/M2 remain 45 degrees).
These are screenshot-based reconstruction choices, not recovered native constants.

At the user's request, driving-car width is increased by 8 percent only. Meshes,
wheel/brake attachment centers and wheel ground probes use the same lateral scale;
normals use the inverse scale. Original height and length are preserved. Original
asset data and M1 viewer remain unchanged. This is an explicit visual calibration,
not a claim that the original mesh dimensions were decoded incorrectly.

Regression tests exercise moving camera translation at 0, 105, 170 and 288 km/h,
braking, reverse, eased turning, bounded speed pullback and original-asset bounding
boxes. Measurements are retained in `follow-fix-assets.log`; rendered captures in
`follow-fix/`. The user subsequently compared the corrected build and accepted M3.

## Final manual acceptance

On 2026-10-13, after the camera tracking, width and curb-crossing fixes, the
user stated: "Okay I did the comparision and the m3 looks good it's completed".
This closes M3's manual comparison gate for input, movement, collision handling
and chase camera in sector 141. M1, M2 and M3 are complete.

The accepted implementation retains the documented provisional physics and
rendering policies. Full-map traversal and sector streaming remain M4 work.
