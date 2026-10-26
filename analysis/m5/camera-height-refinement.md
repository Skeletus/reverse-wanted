# Close-camera height and downhill framing refinement

2026-10-18. Camera-only, user-requested framing preference. This is a small
reversible adapter, not a newly recovered original terrain algorithm.

## Diagnosis

Reviewed `chase-camera-revalidation-20261018.md`, its original/Rust images,
world captures and telemetry, plus saved typed exports of `4713c0`, `47cf00`,
`46b1f0` and the environment follow-up. No additional decompilation was needed.

The installed close profile supplies distance -4.7, height 1.62, pitch 0 degrees
and native FOV 78 degrees. `4713c0` loads these attributes. `47cf00` constructs
eye height H and target height H + tan(pitch)*distance, so both are 1.62 at rest.
The earlier initial-world capture confirms a horizontal look vector/pitch 0.
This is source-backed geometry, not a demonstrated sign or unit-conversion bug.

The ordinary reconstruction flattens heading vertically, consistent with the
event-free `46b1f0` branch. It follows anchor elevation but does not follow the
road tangent. On a downhill, the ground behind the BMW rises toward the eye;
the level camera's clearance over that road decreases. A low, horizontal view
therefore becomes more noticeable. Excessive chassis-pitch coupling is not the
cause of the settled view: pitch affects the supplied forward/response vector,
but the ordinary heading is flattened, and constant speed has no acceleration
response. Original scene banking, terrain queries and transient event modifiers
are still incomplete. They may explain further original/Rust differences.

Projection is unchanged and is not used to correct the complaint. The current
recording-compatible projection remains active. Video alone does not establish
an exact original replacement eye/target height or a terrain-compensation gain.

## Exact change

`crates/nfsmw-drive/src/camera_framing.rs` applies only to close profile index 2:

```text
eye.y    += 0.25 m
target.y -= 0.25 m
```

It runs after the recovered native output and before the existing obstruction
guard. Set both constants to zero to restore the unadjusted view. Far mode is
unchanged. Horizontal eye/target coordinates, horizontal boom distance, native
FOV/projection, acceleration-up vector, scalar/vector filter state and update
order, heading/steering response, and reset behavior are unchanged. Both vertical
offsets are constant in world-up: there is no speed/grade gain, new smoothing,
or change of sign when crossing a crest. Three-dimensional eye/target separation
naturally increases slightly; the horizontal chase distance does not.

The 0.25 m values are explicit host preferences authorized by this request,
not original constants. Eye-only elevation was evaluated first: it worsened
the synthetic 8-degree uphill lower-edge clipping from 26 to 37 pixels because
the nearby bumper remained too far below the target. Lowering the target as well
eliminated that clipping without changing distance or zoom. No vehicle or asset
adjustments were used to obtain these results.

## Controlled comparison

New `--camera-framing-captures DIR` produces same-body before/after pairs using
the active camera path and original BMW meshes. Nine scenarios cover stationary,
constant speed, acceleration, downhill/uphill, flat-down-flat/flat-up-flat,
gentle turns and sharp turns. Grade fixtures use +/-8 degrees and smooth
two-second cosine transitions. They impose camera inputs without stepping physics
and render a moving tangent plane; these are not actual Rockport downhill replays
or evidence that original spatial queries are reproduced. Obstacle avoidance is
disabled only in this synthetic fixture. Production collision handling is intact.

Before is the current native reconstruction, including the corrected world-space
acceleration tilt, with this adapter undone. It is not the much older host-fit
camera. Each pair shares identical vehicle mesh transforms, projection and up.

Values at 3 seconds, with normalized screen coordinates (origin at upper left):

| Scenario | Eye height before/after | Target height before/after | Downward pitch before/after | Car center Y before/after | Width before/after |
|---|---|---|---|---|---|
| Stationary | 1.62 / 1.87 m | 1.62 / 1.37 m | 0 / 6.073 deg | .744 / .709 | .313 / .306 |
| Constant 100 km/h | 1.62 / 1.87 m | 1.62 / 1.37 m | 0 / 6.069 deg | .744 / .709 | .313 / .306 |
| Downhill 8 deg | 1.62 / 1.87 m | 1.62 / 1.37 m | 0 / 6.073 deg | .674 / .657 | .292 / .288 |
| Uphill 8 deg | 1.62 / 1.87 m | 1.62 / 1.37 m | 0 / 6.069 deg | .797 / .756 | .334 / .321 |

Horizontal boom is identical within each pair (about 4.7 m in these cases).
Projected size changes slightly because viewing angle changes, despite fixed
distance/FOV. Stationary width decreases about 2.3%; downhill about 1.3%.
Full metrics: [summary.json](camera-height-comparison/summary.json).

Screenshots:

- [Stationary](camera-height-comparison/stationary-090.jpg)
- [Constant speed](camera-height-comparison/constant-090.jpg)
- [Acceleration in the original world](camera-height-comparison/02-accelerate-world.jpg)
- [Downhill](camera-height-comparison/downhill-090.jpg)
- [Uphill](camera-height-comparison/uphill-090.jpg)
- [Descending transition](camera-height-comparison/flat-down-flat-060.jpg)
- [Ascending transition](camera-height-comparison/flat-up-flat-060.jpg)
- [Gentle turn](camera-height-comparison/gentle-turn-090.jpg)
- [Sharp turn](camera-height-comparison/sharp-turn-090.jpg)

The comparison directory also includes all five snapshots through each slope
transition. In the inspected stationary/downhill/world-acceleration images the
view exposes more ground ahead while retaining the BMW in the lower image.
These are visual framing checks, not proof of a perceptually identical original
camera. Steep uphill framing still has a smaller lower margin than level ground.

## Validation and scope

- All 77 drive tests passed, including installed-asset tests, camera kernels,
  world-space up, movement/reset guards, existing camera scenarios and new framing
  tests: `camera-height-drive-tests.log`.
- Strict workspace/all-target Clippy passed: `camera-height-clippy.log`.
- Formatting check passed; playable build logs are retained.
- 1,629 before/after sample pairs across nine scenarios preserve horizontal boom,
  FOV, world up, speed and grade exactly in CSV. Eye/target vertical deltas are
  constant. The fixture checks that the added eye delta introduces no varying
  motion through grade changes. This does not certify the native base camera is
  jitter-free in every real road condition.
- All adjusted sample boxes are vertically inside the image. The prior 26-pixel
  uphill clipping is eliminated. `tools/compare_m5_camera_framing.py` asserts the
  bounds, offsets and preserved signals and produces the paired images.
- 90 GPU frames (45 before/after pairs), plus seven original-world self-test
  captures covering acceleration, braking, steering, handbrake, reverse and reset.
- No physics, transmission, suspension, audio, HUD, assets or map bounds changed.
  Diagnostic mesh transforms apply only to supplied capture frames. The native
  camera module only gains a profile-index accessor; its algorithms are unchanged.

The initial eye-only fixture failure/log and CPU comparison remain available to
show why that candidate was rejected. Final comparisons use the paired offsets.
Original terrain/event reconstruction, actual route-aligned downhill recordings
and user manual evaluation remain outstanding; this change does not claim to
resolve those broader differences.

Reproduce:

```powershell
$env:NFS_MW_ROOT = 'D:\NFS MW\Need for Speed Most Wanted 2005'
cargo test -p nfsmw-drive -- --include-ignored
cargo build -p nfsmw-drive
.\target\debug\nfsmw-drive.exe --game-root $env:NFS_MW_ROOT --no-audio --camera-framing-captures analysis/m5/camera-height-repeat
& 'D:\Ancondaa\envs\plant_disease\python.exe' tools/compare_m5_camera_framing.py analysis/m5/camera-height-repeat analysis/m5/camera-height-repeat-comparison
```
