# Original chase-camera recording reference

Inspected 2026-10-17. This is visual evidence from the supplied original-game
recording, separately from executable evidence. It does not recover a camera
formula. Source `video-gameplay/gameplay-video.mp4`, SHA256
`04cf05f9a613f525165af122560e360d3b3e593bef2c7421bc1b68b05b4c8a8a`,
1280×720, 30 fps, 8710 frames / 290.333 seconds. Timestamps start at the beginning
of the recording, including desktop, menus and loading. The user confirms
keyboard, stock handling tuning, manual transmission throughout, Q down / E up,
and km/h. Subsequent user confirmation: **CLOSE camera throughout; installed
WidescreenFix with FixFOV=1 and Scaling=1 (x360)**. Exact control timestamps are
not recorded. The original executable's unmodified projection alone therefore
does not establish the recording's projection; see the separate injected-module
audit and [selector closure](../chase-camera-cadence-report.md#follow-up-single-player-close-camera-attribute-row-closure).

## Reproduction and evidence

```powershell
& 'D:/Ancondaa/envs/plant_disease/python.exe' tools/measure_m5_camera_video.py video-gameplay/gameplay-video.mp4 analysis/m5/chase-camera-video
```

The script verifies the inspected source hash and 1280×720 dimensions, seeks by
frame index, and retains decoder timestamps. All 91 selected frames decoded;
12 manual annotations were generated. The frame-file inventory, exact requested
frame-index timestamps and Python syntax were checked successfully. `evidence.json` contains the sequence
selection and all measurement definitions. `frames/` holds full-resolution frames;
named sequence contact sheets show their order; `annotated/` holds the manually
measured frames; `screen-measurements.csv` records the original-pixel and normalized
extents. `screen-scale-contact.jpg` places the 12 annotated samples together.
Rectangles are explicit, reproducible **manual annotations**, not automatic
segmentation or inferred physical vehicle dimensions. They include the body,
wheels and wing, excluding shadows, brake-light glow and blur halos where possible.
Edge uncertainty is ±5–12 px per edge; a width can therefore be uncertain by twice
that amount. Lower-edge clipping makes visible height a lower bound. Screen centers
are rectangle centers, not projected chassis centers of mass.

Existing [recording analysis](../gameplay-video/README.md) and its finer first-shift
samples were reused. The complete 30-fps recording has not been labeled frame by
frame. Sequence selection here is bounded and representative.

## Sequence observations

| Case | Recording seconds / evidence | Observation | Limit |
|---|---|---|---|
| Initial stationary framing | 27.0; `launch-00.jpg`, annotated frame 27 | HUD 0; rear-facing car near screen center; wing width about 380 px; bumper reaches the bottom edge. | Spawn/reset settling and brake lamps; not established as a fully settled idle-camera state. |
| Launch and low speed | 27–35; `launch-00.jpg`, `launch-01.jpg` | Apparent car extent shrinks and rises into the image as driving starts. At 31 s / displayed 64 km/h, extent is about 296×236 px. | Initial turn, road grade, acceleration and camera startup are mixed. Does not isolate speed versus acceleration/FOV/distance effects. |
| Shift transitions | 31.9–34.1; `shifts-00.jpg` | Prior visual gear boundaries are (32.3,32.4] 1→2 and (33.9,34.0] 2→3; car remains in the lower-middle screen region. | No separate camera impulse or its parameters can be established from these unaligned shift images. Input/shift/clutch timing unavailable. |
| Sharp corner, braking and lateral motion | 37–43; `corner-recovery-00.jpg` | At 39–40 s the car becomes much larger and shows substantial side surface while the scene heading changes; by 43 s rear framing is restored. Brake lamps visible near 39 s, displayed speed falls. | Cannot separate actual slip, steering, handbrake, impact, velocity-tracking, heading lag, obstruction response, camera selection or player camera input. Do not treat this as a clean yaw-response curve. |
| High-speed acceleration | 123–130; `high-speed-00.jpg` | Displayed speed passes 300 km/h. Rear-facing car remains near horizontal center; strong radial/background blur. At 125 s / 315 km/h, visible extent about 272×209 px; at 130 s / 338 km/h, about 302×231 px. | Blur, grade and camera state affect silhouette. These samples do not show a monotonic decrease in scale with speed. NOS/input state not established for this entire sequence. |
| Near the recording's high-speed region | 130–136; `high-speed-00.jpg` | At 134 s / displayed 345 km/h in tunnel, apparent extent is about 303×226 px, comparable with the earlier 338-km/h sample. | Not a measured steady maximum-speed plateau. The separate user report of ~350 km/h flat W/no NOS is a driving report, not calibrated telemetry for this exact clip. |
| Gentle road bends | 150–154; `road-bend-a-00.jpg` | Background/road direction curves while the car remains in the lower-middle image and its visible side changes; the road ahead curves right at 151 s. | Exact key timing and camera-heading lag angle are unavailable. |
| Further gentle road bends | 161–165; `road-bend-b-00.jpg` | Curving high-speed road, with modest rear/side framing changes. | No constant-speed, symmetric left/right pulse; cannot fit damping constants or angle gain. |
| Alternating left/right side views | 54–60; `alternating-side-views-00.jpg` | At 56 s the vehicle nose projects to the right of the rear; at 59 s it projects to the left. Rear and side visibility changes and then recovers. | Demonstrates relative camera/car heading changes in both directions; exact left/right steering or drift input remains unverified. |
| Road crest / terrain candidate | 68–71; `crest-candidate-00.jpg` | Urban road elevation and rear framing vary as the car travels over a visibly changing grade. | Original terrain heights, chassis suspension state and vertical acceleration unavailable; cannot isolate camera suspension coupling. |
| Stop and recovery | 275–280; `stop-recovery-00.jpg` | Near-zero/zero displayed speed and brake-lamp changes accompany large framing changes. At 277 s / HUD 0 the wing is about 488 px wide and bumper clipped; at 278 s / HUD 0 the width is about 411 px; at 280 s / HUD 19 it is about 340 px. | HUD 0 is rounded; not proof of zero velocity. Changing view at unchanged rounded speed proves speed alone is insufficient to explain this interval; the responsible state/input remains unknown. |

Left/right side-view labels describe relative image orientation, not verified keyboard state.
The sharp-turn sequence supplies lateral-view evidence, but **a sustained drift is
not verified**. There is no isolated camera-reset key event, clean constant-speed
cruise, calibrated flat maximum-speed plateau, or demonstrably stationary long
idle. Those remain requested controlled comparison scenarios, not facts claimed
from this recording.

## Defensible screen measurements

| Time / displayed km/h | Visible width / screen width | Visible height / screen height | Rectangle center (screen fractions) | Important qualifier |
|---|---|---|---|---|
| 27 / 0 | 380 / 29.69% | ≥299 / ≥41.53% | (0.503, 0.792 visible) | Bottom clipped; startup |
| 31 / 64 | 296 / 23.13% | 236 / 32.78% | (0.494, 0.733) | Rising road |
| 34 / 128 | 272 / 21.25% | 202 / 28.06% | (0.511, 0.706) | Different road section |
| 43 / 122 | 252 / 19.69% | 192 / 26.67% | (0.501, 0.700) | Downhill; turn recovery |
| 125 / 315 | 272 / 21.25% | 209 / 29.03% | (0.501, 0.702) | Motion blur |
| 130 / 338 | 302 / 23.59% | 231 / 32.08% | (0.518, 0.724) | Motion blur |
| 134 / 345 | 303 / 23.67% | 226 / 31.39% | (0.511, 0.715) | Tunnel, motion blur |

These are screen-space observations, not target constants. The moving 31-s and
130-s widths are comparable within annotation/pose uncertainty despite their very
different displayed speeds. A camera that moves farther away continuously with
speed is **not established by the recording**. Conversely, the smaller 34-s extent
does not establish a precise speed-zoom function. Distance, FOV, pitch, heading,
target position, obstruction response and grade are not individually identifiable
from one uncalibrated view.

## Comparison requirements

Use the original 16:9 aspect ratio when comparing normalized extents. A 960×540
Rust capture can be resized to 1280×720 for a labeled contact sheet, but pixel
measurements must be normalized before numerical comparison. A differently cropped
image cannot be corrected by simple resizing. Match BMW model/wing, camera mode,
road, heading, body pose and elapsed camera-state settling where possible. Also
record the Rust eye/target/FOV, vehicle transform, velocity, camera dt and occlusion
result, so a framing difference can be attributed to a known state rather than
fitted by arbitrary zoom. Motion blur, damage, reflections and absent rear-view
mirror/HUD change image appearance and should be labeled as presentation differences.

Do not align frames by speed alone: original inputs and physical trajectory are
not known. The source cannot validate the native camera update cadence, exact
world-space distance/height, vertical versus horizontal FOV convention, lag time
constant, spring rates, collision cast radius, reset transition duration, or
heading-versus-velocity blend. Those require original executable or runtime evidence.
No exact camera parity is claimed.
