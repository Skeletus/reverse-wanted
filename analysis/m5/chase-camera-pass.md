# M5 — original chase camera reconstruction

Follow-up 2026-10-18: [current audit and revalidation](chase-camera-revalidation-20261018.md)
corrects acceleration-up coordinate space and records fresh tests/captures. Counts
and results below describe the earlier reconstruction pass.

Scope: camera only. BMW force-based handling, transmission, suspension, original
assets, collision guards and the playable Rosewood boundaries are preserved.
This is an incremental reconstruction; original camera parity is not established.

## Evidence and comparison boundary

- [Original recording observations](chase-camera-video/README.md): SHA-bound
  1280×720, 30 fps footage, 91 selected frames and 12 explicit manual screen-space
  annotations. Pixel observations do not establish exact distances, FOV, road
  grades, button timing or original camera update frequency.
- [Original camera attributes](chase-camera-attributes.json): installed asset
  bytes, inheritance, descriptor fields and both array entries are retained.
- `chase-camera-native-chase/` and `chase-camera-native-typed/`: explicit bounded
  Ghidra seeds with source SHA, assembly, pseudocode and type assumptions. No
  whole-program decompilation or execution is implied.
- [REA session](chase-camera-rea-session.json): the original x86 executable was
  bound by identity. Prior provider timeouts motivated standalone bounded Ghidra
  recovery. No target executable was patched.

The executable SHA-256 is
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`;
`GLOBAL/ATTRIBUTES.BIN` SHA-256 is
`3d0362f2c052b2f93576852f504cb7806b14eefbf83b8531d45dc1d430ec6337`.

## Previous playable implementation

| Behavior | Previous Rust implementation | Evidence status |
|---|---|---|
| Distance | `5.8 + .45*(1-exp(-abs(speed)/25))` | Host visual fit |
| Eye | Heading-relative distance, world height 2.05 | Hardcoded host offsets |
| Target | World height 1.35, heading look-ahead 2 | Hardcoded host offsets |
| Lag | Translate by vehicle displacement, exponential blend at 5.5/s | Host algorithm |
| Direction | Vehicle yaw only | Velocity/drift input missing |
| Projection | Fixed 50° vertical FOV | Host visual fit |
| Obstructions | Mesh segment query, .25 margin, .2 shortening | Host collision adapter |
| Clock | Camera advanced inside every 120 Hz physics call | Host coupling |
| Reset | `dt >= 1` snaps camera | Host sentinel |

The former absolute-position follow-distance error was already corrected before
this pass. The baseline includes that correction. Do not attribute a new change
to that historical bug. The current speed pullback itself is only .45 m; apparent
size must also be checked against projection, target placement and pose.

## Original state recovered in this pass

`481bd0` constructs a type-1 mover with vtable `894cc8`; its update slot +08 is
`47d3c0`. It receives vehicle camera-message state and a camera profile index.
`4713c0` resolves the `camerainfo` asset; the seven indices resolve to `bumper`,
`hood`, `close`, `far`, `superfar`, `drift` and `pursuit`. The BMW race variant
overrides its hood reference; close/far inherit the base car references.

`46f2b0` interpolates the speed-dependent parameter packet; this packet is
distinct from the two-entry arrays in a `camerainfo` asset. Asset array index 1
is selected only when `6bf530` returns 3. `6bf530` reads global `982b3c`; its
bounded writer inspection does not establish the gameplay names of all modes.
The second asset array entry must not be described as the high-speed value.
The subsequent selector trace closes ordinary single-player close/far plus
rear-view mirror: primary View1 and mirror View3 yield state1, selecting row0.
State3 requires a separate View2 mover. See the cadence report's selector
follow-up; row1 is not supported as a way to fit this recording.

`6513c0` is a scalar cubic state machine, `651790` retargets vector components,
and `651980` advances its three scalar instances. Recompute flag, phase, state,
current/target value and current/target slope matter. In particular the native
recompute flag can keep state 2 active on each update, and the polynomial slopes
are not multiplied by the duration as in a conventional Hermite formulation.
`47d3c0` advances filters before `47cf00` assigns their next targets.

`46b1f0` distinguishes velocity direction from vehicle forward direction;
`47ce80` supplies additional distance/height scaling from its original table.
Original camera collision/terrain paths include `470fe0` and `47c6f0` and depend
on the original spatial query system. Their discovery does not establish that
the existing Rust mesh query implements their complete semantics.

## Reproducible visual validation

[Preserved baseline protocol](chase-camera-baseline/README.md) describes 14
scenarios. Native-driving cases use unchanged force-based physics. Constant
speed, lateral motion and controlled heading cases explicitly impose observed
camera inputs without stepping physics; they are camera tests, not handling
measurements. An exact copy of the old camera is retained in the diagnostic
tool only, for comparing two views of identical car meshes and body state.

`--camera-scenarios DIR` writes CPU traces;
`--camera-gpu-captures DIR` also writes GPU snapshots at 1280×720. The fixture
replaces scenery with a labeled diagnostic floor and does not change playable
geography. `tools/compare_m5_camera.py CAPTURES OUTPUT` summarizes pose, heading,
pitch, FOV and projected car bounds, and produces paired images. Original-video
pairs remain explicitly unmatched in road, input and camera mode.

The video shows a wing width around 380 px at stationary 27 s, 296 px at 31 s
(HUD 64 km/h), and 302 px at 130 s (HUD 338 km/h). Stationary framing is larger,
but these moving examples do not establish continuous zoom-out with speed.
At 277 and 278 s both HUD readings are zero while framing changes substantially;
rounded speed alone is insufficient to explain camera state.

## Integration and unresolved dependencies

Active in the playable `Drive`: original close-profile asset lookup, response-table
sampling, native scalar/vector cubic filters, velocity/forward heading blend,
five-sample response filter, local eye/target/up construction, native angle math,
guarded longitudinal acceleration acquisition, reference-speed distance stretch,
and primary-view independent-axis projection. `--chase-camera close|far` selects
the corresponding original profile. The user confirmed that the recording uses
**close chase throughout**; close is now the playable default. Earlier far-profile
traces/captures are retained in `chase-camera-current`; the matched preference
pass is `chase-camera-close-current`. Camera mode is now known, while roads,
timed inputs, scene state and camera pose remain unmatched.

The reference-speed dependency is **not** the user's 350 km/h observation:
`4725d0 -> 40e440 -> Transmission 404010 +1c -> 692580 -> 66c610` supplies
camera-message +14. This is the existing recovered `engine_tire_mix_divisor`
calculation, reused from the native asset profile without changing its original
fallback boundary. An early provisional `4040e0` label came from untyped
pseudocode; assembly resolves it to Transmission `404010`.

`468fa0` supplies response +40 from `(new_speed-old_speed)/dt` along the vehicle's
full forward axis, admitted only for positive dt and displacement/dt strictly
below the original 300-unit guard. It is not a guessed full acceleration vector.
The host provides current simulated position, velocity and orientation to this
recovered acquisition kernel. Its coordinate/render-origin correspondence still
requires matched original runtime measurements.

The original scheduler constructor uses a 1/60 s step. The call chain is
`663d30 -> 642e60 -> 64a680 -> 480e40 / 480c10 -> 47c880 -> mover+08 -> 47d3c0`.
The camera receives aggregate scheduler duration after the physics batch. Runtime
visual updates now receive admitted simulation duration once after the host's
120 Hz physics batch and accumulate the original 1/60 s camera quantum. They
neither run once per physics substep nor consume raw stall wall time. The host's
existing bounded long-delay policy is preserved; native timer overrides, paused
single-step paths and wall-clock behavior during overload are not reproduced.
Offline driving fixtures retain explicitly chosen visual update cadence; camera
scenarios use 30 Hz presentations with unchanged 120 Hz physics.

`6cf400` computes separate horizontal and vertical angle scales. The vertical
half-angle uses target height/width × the original 1.15 factor before integer
conversion. Original target setup confirms those members are dimensions. At
90° and 16:9 this yields a quantized 58.216553° vertical angle. The renderer now
uses both original axis calculations instead of its prior fixed 50° vertical
projection. Right-handed/world-Y-up and wgpu depth conventions remain explicit
platform conversions; f32/f64 ports do not promise bit-exact x87 intermediates.
See [cadence and projection evidence](chase-camera-cadence-report.md).

Still isolated/unresolved: original camera obstruction and terrain queries
(`470fe0`, `47c6f0`); procedural camera motion (`47bec0`); transient events,
impact/recovery timers and look-back/device inputs; scene banking contribution
(`47c440`); complete user preference/state transitions and other view contexts;
runtime changes to the executable response tables; exact source-body render-pose
interpolation. The ordinary distance-scale default is 1, with event modifiers
omitted explicitly. The existing mesh obstruction guard is preserved as a host
adapter, with no claim that it equals the native spatial system. No invented
visual lean or vehicle handling change compensates for these gaps.

The first baseline run exposed a synthetic-fixture error: imposed public vehicle
position did not move the internal native render-body origin. Its seven
native-driving cases remain valid; synthetic projection metrics from that run
must not be used. The corrected camera-only fixture translates only its supplied
render frame and validates finite positive projected bounds. Current paired
captures evaluate both cameras against the exact same corrected body frame;
they are the authoritative synthetic before/after comparison. Earlier logs and
captures are retained to expose this failed fixture rather than silently hiding it.

## Coverage audit

### Recording projection caveat

The user confirmed that the video was recorded with the installed copy at
`D:/NFS MW/Need for Speed Most Wanted 2005`. That installation includes
`scripts/NFSMostWanted.WidescreenFix.asi` and an INI with `FixFOV=1`, `Scaling=1`
(documented there as Xbox 360 scaling), `FixHUD=1`, and `RearviewMirrorFix=1`.
The recording is therefore associated with a configured FOV-modified installation;
the unmodified executable projection alone is not sufficient to reproduce its
framing. Loading/actual runtime effects require the separate module evidence.

[The installed-module audit](chase-camera-widescreen-evidence.md) verifies that
this exact ASI patches `6cf400`'s projection operands. The user-confirmed
Scaling1 path changes X/Y numerators and half-angle calculation, while retaining
the native 1.15 branch. These are recovered module algorithms, not constants
chosen to match video pixels. They are active only in the explicitly selected
`--camera-projection recording` compatibility mode; `original` retains the
unmodified executable projection. Both use identical native camera motion and
vehicle simulation. Other patch options and unrelated module hooks are not ported.
The user explicitly selected recording-compatible FOV as the playable default.

The user-confirmed close-profile unmodified test projects approximately 562 px
of full-car width at rest and 421 px at an imposed 350 km/h. The recording's
manually measured visible/wing widths are approximately 380 px at rest and
302 px at HUD 338 km/h. Metrics, road, transients and input states differ; these
numbers explicitly expose a remaining framing mismatch. No offset, FOV multiplier
or vehicle scaling was fitted to eliminate it.

The existing user-requested 1.08 visual BMW width scale is also preserved. It
affects screen-width comparisons and wheel support track; this camera pass does
not change it to compensate for projection differences. Original video silhouette
edges include motion blur and clipping, while projected Rust bounds include all
transformed car vertices. Comparisons must keep those metric differences visible.

The controlled close-camera projection comparison isolates the installed patch:

| Rust signal | Unmodified projection | Recording Scaling1 projection |
|---|---:|---:|
| Stationary boom |4.700m|4.700m|
| Stationary projected full-car width |562.12px|401.07px|
| 350km/h imposed-state boom |5.496m|5.496m|
| 350km/h projected full-car width |420.76px|300.21px|
| Effective vertical FOV |50.44°|68.41°|

The source-backed projection change explains a substantial scale difference
without changing camera distance or vehicle size. The recording's approximately
302px visible width at HUD338km/h is close to the corrected test's 300px, but
that is an unmatched observation, not a calibration or parity result. Vertical
framing still differs: the corrected Rust stationary car spans approximately
y401..671 versus original y421..720 (bottom-clipped), and the high-speed Rust
test spans y395..593 versus original y406..637. Roads, body pose, inputs,
procedural motion and metric boundaries remain different. No camera height or
pitch tuning was applied to hide those differences.

| Requested behavior | Status |
|---|---|
| Selection / initialization | Constructors and profiles recovered; recording close preference confirmed by user; complete original preference manager remains isolated |
| Vehicle-relative position / orientation | Ordinary geometry and heading filters active; source pose interpolation remains an adapter |
| Distance / height / speed response | Asset values, reference-speed stretch and response packets active |
| FOV / aspect | Primary view projection active; other native view types isolated |
| Lag / damping / direction tracking | Original cubic state, update order, velocity blend and backward reflection active |
| Acceleration / braking response | Original guarded speed derivative, response curve and five-sample average active |
| Suspension / uneven terrain | Physical vehicle pose remains intact; original scene banking and terrain correction unresolved |
| Drift / steering | Velocity-relative heading active; look-back/device overrides and special drift/pursuit mode selection incomplete |
| Collision avoidance | Existing host mesh guard preserved; native scene query chain isolated |
| Reset / transitions | Ordinary filter snapping and independent visual clock active; event/state transitions incomplete |
| Cadence | Original scheduler initialization and aggregate dispatch recovered; host overload/pause adapters declared |
| Original-game parity | Not established; matched original inputs, roads and runtime camera traces still needed |

Manual use from the repository root:

```powershell
.\target\debug\nfsmw-drive.exe --game-root "D:\NFS MW\Need for Speed Most Wanted 2005" --rosewood --chase-camera close --camera-projection recording
```

Close chase plus `--camera-projection recording` are now the confirmed defaults.
Use `--camera-projection original` for the
unmodified projection. The recording-compatible capture set is
`chase-camera-recording-current`; unmodified close captures remain in
`chase-camera-close-current`, and far captures remain in `chase-camera-current`.

Q/E manual transmission and all driving controls are unchanged. Use
`--chase-camera far` to inspect the other recovered profile. Diagnostic camera
scenarios use the default close profile; the preference flag applies to ordinary
playable driving. The original high-speed acceleration discrepancy remains a
separate M5 investigation and is not hidden by these camera changes.

Native-driving camera fixtures use the established automatic test default,
whereas the recording uses manual Q/E. The playable default remains manual.
Acceleration and gear-change timing in these fixtures are declared test inputs,
not a synchronized replay. Existing manual shift scenarios/regressions also pass;
the camera consumes actual resulting vehicle state without a guessed shift kick.

## Validation results

192 workspace tests and all 15 installed-asset driving tests pass, including
camera profile inheritance/source mutation, original response-key extraction,
guarded acceleration acquisition, cubic state transitions, native and recording
projection branches, camera scheduling, manual shifts and low-speed dynamics.
Strict all-target workspace Clippy and the playable build pass.

All 12 pre-existing suspension/rigid-body scenario CSVs remain byte-identical;
see `chase-camera-roll-comparison.log`. The projection-only comparison verifies
21,868 trace rows with all 41 non-projection columns identical across original
and recording modes, including vehicle position/velocity, gear/RPM, body angles,
angular velocity, suspension displacement, camera eye/target and guard outcomes;
see [projection motion regression](chase-camera-projection-motion-regression.json).

Logs: `chase-camera-final-workspace-tests.log`,
`chase-camera-final-original-assets.log`, `chase-camera-final-clippy.log`,
`chase-camera-final-format.log`, and `chase-camera-final-build.log`.
The source-bound global evidence index now includes 558 original-executable
exports and separately references the ASI artifact, keeping their SHA identities
distinct. Early failed fixture/interim build logs remain preserved.

The final default-mode build was exercised without `--camera-projection` or
`--chase-camera`: its asset report confirms close profile index2 and recording
WidescreenFix Scaling1. Seven original-world GPU frames were generated on the
Vulkan adapter, including acceleration, braking, steering, handbrake, reverse
and reset; see [steering capture](chase-camera-recording-rockport-gpu/04-steer.png)
and `chase-camera-recording-rockport-gpu.log`. Scripted self-tests retain their
automatic transmission fixture; interactive driving defaults to manual Q/E.

The completed recording-projection scenario set contains 182 GPU frames across
14 scenarios, with 91 pairs sharing the same vehicle pose. The comparison tool
produced ten selected before/after pairs and three annotated original-recording
pairs. See [comparison measurements](chase-camera-recording-comparison/camera-comparison.json),
[stationary before/after](chase-camera-recording-comparison/stationary-1200-before-after.jpg)
and [high-speed original/Rust comparison](chase-camera-recording-comparison/original-130.000-constant-high-0360.jpg).
The original/Rust pairs are illustrative: the original high-speed frame reads
338km/h while the imposed Rust fixture is 350km/h, and their roads, inputs and
camera histories differ. Final world and comparison captures were visually
inspected. They establish a functioning integration, not synchronized parity.

A final bounded trace closes `64c2d0` and its immediate consumers `64c270` and
`64c420`: these advance and sample procedural camera channels, not rendered-pose
interpolation. They remain isolated pending complete event acquisition. Original
presentation interpolation and camera/vehicle alignment above the visual clock
cadence remain unresolved; no invented anchor-transport correction was added.
See the [cadence follow-up](chase-camera-cadence-report.md).
