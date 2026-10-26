# Original gameplay recording — M5 reference evidence

Analyzed 2026-10-17. Source: `video-gameplay/gameplay-video.mp4`, 586468631 bytes,
SHA256 `04cf05f9a613f525165af122560e360d3b3e593bef2c7421bc1b68b05b4c8a8a`.
The decoder reports 1280×720, 30 fps, 8710 frames, 290.333 seconds.
Recording timestamps below include desktop/menu/loading time; gameplay begins near
27 seconds and ends near 286 seconds.

The user confirms manual transmission throughout, including races/free roam;
**Q downshifts and E upshifts**. Prior comparison baseline: keyboard, no handling
tuning, km/h. Exact executable hash, BMW attribute identity, installed mods,
camera settings and recording-to-simulation timing were not established from pixels.

Follow-up: [manual transmission integration](../manual-transmission-pass.md) now implements Q/E manual mode and corrects the RPM feed/range using executable evidence. Descriptions of the missing input path and9000 dial below describe the pre-integration baseline.

## Evidence and sampling

- `overview/`: full-duration samples every 10 seconds and two contact sheets.
- `one-second/`: 267 full-resolution samples from 22 through 288 seconds.
- `first-shifts/`: 30 full-resolution samples from 31.5 through 34.4 seconds,
  every 0.1 second (three recorded frames).
- `details/`: enlarged/cropped HUD, gear and camera sequences for inspection.
- Each extraction has source metadata, requested frame indices and decoder-reported
  timestamps. All 327 requested samples decoded successfully. Source is unchanged.

This is sampled visual analysis, not instrumented original-game telemetry or an
audio analysis. HUD speed is a displayed integer; RPM readings from the dial are
approximate. Capture cadence does not establish the original physics update rate.

## Findings

| Recording time | Observed behavior | Implication and limit |
|---|---|---|
| 27–30 s | Starts at displayed zero; RPM rises markedly while speed remains low; launch includes steering and illuminated brake lamps in some frames. | Supports investigating launch coupling. Engine RPM alone cannot separate clutch slip from driven-wheel slip; this is not a clean straight full-throttle acceleration benchmark. |
| 31.5–32.3 s | First gear remains selected with speed roughly 80 km/h and needle near the upper RPM region; upshift cue is lit. | Manual mode can retain first gear while an upshift is suggested. Do not apply automatic crossover decisions to this reference. Exact pedal state/limiter cycles are unrecorded. |
| (32.3,32.4] s | Gear changes 1→2; adjacent sampled displayed speeds are 79 and 78 km/h. | Original manual transition reference, bounded to 0.1 s. This is displayed gear-change time, not E-key latency. |
| 32.4–33.0 s | Gear already shows 2 while needle remains high, then drops toward a lower RPM region as speed increases. | Gear state and engine/needle response are distinct. Do not force RPM instantly to a road-speed/ratio target. This interval is not a measured clutch-disengagement duration. |
| (33.9,34.0] s | Gear changes 2→3; upshift cue visible before the change. Needle again settles after the indicator changes. | Second repeatable visual transition, also bounded to 0.1 s. |
| 37–43 s | Corner/deceleration sequence shows a large change in car framing and side visibility, followed by recovery toward a rear view. | Useful camera-heading/framing reference. Steering, braking, road geometry, impacts and possible camera control are confounders; not a clean turning-radius or roll test. |
| 123–135 s | High-speed running, fifth then sixth gear, HUD above 300 km/h. | Useful high-speed framing/manual top-gear reference. Grade, throttle, NOS state and vehicle configuration preclude a defensible drag/acceleration fit. |
| 277–282 s | Displayed zero/very-low speeds, RPM and camera framing continue changing. | Useful stop/camera-settling reference. A zero HUD sample cannot establish zero physical velocity or quantify creep. |

Representative evidence: [first shifts](details/shift-hud-00.jpg),
[gear-only crops](details/gears-first-shifts.jpg),
[launch](details/launch-sequence.jpg), [corner/camera](details/camera-sequence.jpg).

### Manual transmission versus the playable Rust vehicle

The playable input currently exposes throttle, brake, steering and handbrake only
(`nfsmw-render/src/lib.rs`, `DrivingInput` and keyboard mapping). It does not expose
Q/E, a transmission-mode setting, or manual action repeat/debounce. The native
playable update always dispatches ordinary automatic gear selection
(`nfsmw-vehicle/src/native_playable.rs`). This is a concrete feature gap; the
current automatic behavior cannot be judged as manual-mode fidelity.

Existing original evidence provides a starting chain:

1. `InputPlayer 6a8870` processes manual delta through `69ce20` before direction/
   pedal and idle-brake helpers. `69ce20` reads actual gear/max gear, clamps the
   requested ordinal, rejects reverse/no-op actions, and dispatches through owner/
   controller gates. Interface types and alternate `695810` path remain incomplete.
2. `6af600` is a manual-override wrapper with owner/state gates, shared `6a0aa0`
   dispatch, and a successful-request 1.25-second override write. Override within
   automatic mode must not be equated with fully manual mode.
3. Shared `6a0aa0 → 6920d0` gear/shift/clutch changes and `6919c0 / 691a10 /
   6af740` crank/clutch dynamics already have active native implementations.
   They do not directly overwrite engine RPM. Original manual-mode gates, action
   dispatch and full-mode automatic suppression still require dependency resolution.

See [automatic integration](../automatic-transmission-integration.md),
[pedal evidence](../player-pedal-idle-brake.md),
[69ce20 export](../ghidra-direction-input/0x69ce20.txt), and
[retained 6af600 assembly](../launch-controller-reset-assembly.txt).
No new decompilation or guessed shift policy was introduced during video analysis.

### Camera versus the playable Rust vehicle

The current camera is explicitly a host visual fit (`drive.rs::update_camera`):
world-up eye height 2.05 m, target height 1.35 m plus 2 m yaw-forward, exponential
smoothing rate 5.5/s after transporting by chassis displacement. Chase distance is
`5.8 + 0.45*(1-exp(-abs(speed)/25))` meters. The renderer uses constant vertical
FOV 50 degrees and world-up. Boom collision checks remain active. There is no
recovered original camera controller, dynamic FOV, shift impulse or roll coupling.

At 27 s the rear body almost reaches the bottom edge; at 31 s it is smaller and
higher in frame. Around 39–40 s the body becomes much larger/partly clipped and
exposes a side view. At 130 s high-speed framing is smaller with strong background
blur. These changes are real image observations, but they cannot uniquely identify
distance versus FOV, target movement, pitch, heading lag or collision shortening.
Do not tune the 5.8/0.45/5.5 constants to these unmatched frames. Recover the native
camera configuration/state path and compare matched roads/views first.

### Physics, suspension and HUD

Launch shows engine/road-speed separation. Wheel angular speeds, normal loads,
clutch torque, steering input and tire slip are absent, so original tire coefficients,
inertia, spring rates and torque cannot be numerically recovered from this video.
The corner and braking sequences contain grade, steering and camera changes;
body roll cannot be isolated by measuring the roof/wing against the image horizon.
Existing suspension and physical roll remain unchanged pending stronger evidence.

The recording establishes two unresolved HUD differences: its dial is numbered
through **10**, and the localized label reads **km/h**. Current Rust loads the
9000-line dial using an assumed 8500 RPM range input and the English `KM/H` label.
Recovered `569730` range selection does not establish that assumed upstream range
input or selected skin/profile is correct for the recorded car. Investigate caller
range/redline values, HUD selection, localization and vehicle identity before
changing the verified selector algorithm. The visible upshift cue is another
currently missing presentation component.

## Next evidence-backed work

1. Complete fully manual mode/action gates, retaining shared native shift/crank/
   clutch logic; implement Q/E once that dependency chain is resolved. Validate
   the two original gear/needle sequences, plus downshifts, reverse/neutral,
   held-key repeat, failed requests and mode initialization.
2. Recover original camera controller/configuration and compare matched low-speed,
   straight high-speed and corner-release sequences, independently of physics.
3. Audit upstream tach range/skin/localization against this recording.
4. Record input-timed straight launch/braking and left/right pulses on a known
   flat road to obtain usable acceleration, stop, steering and roll comparisons.
   Existing footage remains a behavioral reference, not a controlled numerical fit.

Re-extract using an existing Python environment with OpenCV and Pillow:

```powershell
& 'D:/Ancondaa/envs/plant_disease/python.exe' tools/sample_gameplay_video.py video-gameplay/gameplay-video.mp4 analysis/m5/gameplay-video/overview --interval 10
& 'D:/Ancondaa/envs/plant_disease/python.exe' tools/sample_gameplay_video.py video-gameplay/gameplay-video.mp4 analysis/m5/gameplay-video/one-second --interval 1 --start 22 --end 289 --width 1280
& 'D:/Ancondaa/envs/plant_disease/python.exe' tools/sample_gameplay_video.py video-gameplay/gameplay-video.mp4 analysis/m5/gameplay-video/first-shifts --interval 0.1 --start 31.5 --end 34.5 --width 1280
```

Only analysis/extraction tooling and documentation changed. Vehicle dynamics,
suspension, camera, automatic transmission, idle brake, collision guards and
Rockport boundaries are preserved. No parity claim and no new milestone.
