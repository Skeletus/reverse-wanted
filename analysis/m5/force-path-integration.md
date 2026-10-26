Subsequent integration: see [manual-feedback-pass.md](manual-feedback-pass.md). Native central player steering and asset gear efficiencies are now active; statements below describe the earlier force-path pass.

# M5 contact-to-body integration pass

This continues M5; engine blending, native steering split and verified mass stay
enabled. Manual comparison will be performed by the user. Passing Rust regression
tests is not evidence of original handling parity.

## Replacement boundary, recorded before implementation

Active baseline: scalar longitudinal speed, no independent lateral velocity,
bicycle yaw from speed/steering, visual ground-height suspension. Required native
replacement: wheel point velocities -> contact normal/signed distance -> travel
and progressive spring/damper/anti-roll -> projected tire load -> quantized slip
angle and load curves -> wheel force -> body force/torque -> native rigid-body
integration. Force-based yaw must emerge from wheel moments rather than bicycle
curvature. Braking must affect wheel torque/spin and available grip.

Expected observable changes: retained lateral momentum, force-limited cornering,
load-sensitive grip, independent wheel rotation and spring response. These are
algorithm expectations, not measured agreement with the original game.

The integration may retain the current render-triangle world as an explicitly
declared geometry adapter. It must not label this adapter the original spatial
collision query. Missing contact must preserve the current geographic guard;
original airborne dynamics cannot permit escaping the loaded M4 region.

## Active playable data flow

The original-asset loader enables `native_playable` by default. The old scalar
road acceleration, direct brake deceleration, bicycle yaw and visual height
suspension are bypassed when this profile is configured. Legacy callers without
the profile retain their previous behavior.

| Active component | Original evidence | Input provenance / boundary |
|---|---|---|
| Contact preparation, retention, signed distance and normal projection | 0x671530, 0x789cc0, 0x6aa020 | Existing render-triangle spatial query; native triangle-normal rule and vertex plane |
| Spring, progressive load, damper and paired anti-roll | 0x6aa020 | Original chassis units, travel and wheel positions; previous-frame compression |
| Quantized slip, load curves and wheel angular update | 0x69da90 and dependencies | Original 257-entry angle LUT, executable curves, initialized runtime globals |
| Surface and per-wheel controls | 0x6e9790, 0x6a9b40, 0x68ef10 | Recovered native fallback surface; render triangles lack native material IDs |
| Rear assist and launch modifiers | 0x6a9760, 0x69eac0 | Recovered curves; absent owner/damage/controller interfaces declared explicitly |
| Ordinary crank, clutch coupling and induction spool | 0x6af740, 0x692140, 0x692380, 0x692690, 0x692c50 | Actual wheel angular state; asset-derived peak torque RPM 5150; original shift timer remains absent |
| Differential torque distribution | 0x68efa0, 0x68f0d0 | Original transmission fields; previous-frame wheel state |
| BMW body inertia and center of mass | 0x689820, 0x685240, 0x6e8f50, 0x68d800 | Original GLOBALB collision bounds, inherited racer body layout, chassis attributes |
| Aerodynamic force and application point | 0x68d8e0, 0x66bae0 | Original chassis fields and executable constants |
| Force and moment accumulation | 0x697620, 0x6977f0, tail of 0x6aa020 | Per-wheel force points; native yaw moment scaling |
| Body integration, orientation/inertia refresh and low-speed stop | 0x6978f0, 0x6a7050, 0x69d120, 0x699fb0 | Prior forces integrate before current accumulation; original gravity from racer layout |

Wheel moments now produce yaw and lateral velocity persists in world space.
Independent wheel spin and suspension compression drive the visual wheels.
Native wheel ordinals are mapped to the renderer explicitly; native-to-host
orientation uses a proper rotation, not a reflection.

## Remaining adapters and isolated behavior

Original spatial collision queries, per-triangle native material IDs and body
collision impulses remain unresolved. Existing three-sphere obstacle rejection,
loaded-region support guard and reset are preserved. These guards prevent leaving
the M4 region; they do not reproduce native airborne/impact behavior. The native
airborne branch is not claimed active. Central player steering input shaping and
automatic shift selection still use declared host policies. The host runs at
120 Hz; the original simulation clock is not yet established. Geometry rejection
samples movement at <=0.15 m without rerunning tire filters.

BMW extents are [0.938, 0.621, 2.284] m; diagonal inertia is approximately
[2427.6624, 5283.6343, 548.3769] kg m² with the original axis multipliers. Native
tire radius is 0.3433 m. These values come from assets and traced constructors,
not handling tuning. See `bmw-rigidbody-parameters.json` and subsystem ledgers.

## Reproducible comparison

Set `NFS_MW_ROOT`, then run `tools/run_m5_force_scenarios.ps1`. Five CSV traces use
the playable native profile on a synthetic flat course: acceleration, braking,
circle, steering pulse and cornering. Suspension settles before each scenario;
rolling starts are reached through throttle inputs. JSON comparisons reference
prior Rust traces, **not the original game**. Position, velocity, angular velocity,
engine RPM, gear and per-wheel loads are retained for diagnosis.

The user will perform original-game driving comparisons. No original matched
measurements exist yet; M5 remains in progress. Exact acceptance still requires
matching game/car configuration, initial speed, road, steering/throttle inputs,
frame timing and measurement definition.

## Validation of this pass

- Workspace: 146 tests passed; 19 opt-in tests ignored. Six original-asset drive
  tests passed separately, including playable settled idle, acceleration, turning,
  braking/restart, reset and forward gear selection during partial-throttle drift.
- Five end-to-end contact/body tests and five Python measurement tests pass.
  Strict workspace Clippy and formatting checks pass.
- All five original-asset flat-course traces complete. Rust diagnostics: 0–100
  km/h 2.6783 s; these are unpaired measurements, not parity claims.
- Rosewood simulation: acceleration, braking, steering, support-boundary stopping
  and reset pass. This short run remains in its initial resident sector.
- Seven GPU captures were produced in `native-force-render`; initial and steering
  captures were visually inspected. Body pose and independent wheel motion render.
- The longer route check streamed 55 sectors and reached waypoint 364 before the
  test controller hit the existing obstacle proxy and became stuck. The complete
  M4 route regression therefore **does not pass** for this handling/controller
  combination; no full-district traversal claim is made. Raw failed log remains
  in `native-force-route/route-check.txt`. Collision geometry/guards were not
  relaxed to make the test pass.
- A settled 0.3-throttle flat start creeps backward approximately 0.326 m/s after
  three seconds. Gear selection now follows explicit forward/reverse input
  intent, so drift cannot automatically select reverse. The creep remains a
  documented unmatched discrepancy; no arbitrary wheel-torque clamp was added.

Logs use `native-force-` prefixes. Previous failure logs are evidence of
intermediate integration defects, not passing acceptance. See
[manual-comparison.md](manual-comparison.md) for the user's driving checklist.
