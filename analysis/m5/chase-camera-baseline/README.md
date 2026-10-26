# M5 chase-camera diagnostic protocol

This fixture records the playable camera independently of any camera-driven
vehicle changes. All ordinary vehicle kernels and original BMW assets remain
active. The isolated checker floor is not part of playable Rockport geography.

Run from the repository with the installed original game available:

```powershell
target/debug/nfsmw-drive.exe --game-root 'D:/NFS MW/Need for Speed Most Wanted 2005' --camera-scenarios analysis/m5/chase-camera-baseline
target/debug/nfsmw-drive.exe --game-root 'D:/NFS MW/Need for Speed Most Wanted 2005' --camera-gpu-captures analysis/m5/chase-camera-baseline
D:/Ancondaa/envs/plant_disease/python.exe tools/compare_m5_camera.py analysis/m5/chase-camera-baseline analysis/m5/chase-camera-baseline/comparison
```

`camera.csv` records 120 Hz **diagnostic** samples, not an assertion about the
original camera's update cadence. The driver camera hook determines actual
sampling behavior. `active` is the current playable camera. `previous_host`
retains the exact pre-investigation camera fit (50° vertical FOV, exponential
speed pullback, transported first-order smoothing) solely as a comparator. Its
boom collision path is omitted because this fixture has only a flat floor.

Native-driving cases are stationary input, launch, braking, left/right steering,
neutral recovery, and reset. They settle the actual native vehicle for two
seconds, then apply declared test inputs for ten seconds. Existing automatic
mode is retained for this fixture; input histories are in the CSV. No speed,
orientation, angular velocity, RPM, suspension, or wheel state is injected.
Collision/boundary activation invalidates a native-driving case.

The separately labeled `imposed_camera_state` cases hold 10, 100, or 350 km/h,
introduce lateral velocity in both directions, or rotate chassis heading in both
directions. They impose vehicle state and call only the camera hook: no vehicle
physics step occurs. These are camera transfer tests, not acceleration,
drifting, constant-speed control, or vehicle-stability measurements. Poses stay
within the isolated floor.

GPU snapshots use original BMW meshes, wheel/body transforms, HUD, and the same
renderer path as driving. Active/previous-host pairs share the identical body
pose and use 1280×720. CSV screen bounds project every original car vertex after
the actual mesh transform. Bounds include wheels and may extend beyond the
viewport. They measure camera projection rather than computer-vision detection.

The comparison tool creates metric summaries and representative paired images.
Optional original recording comparisons use `--original-video PATH --pair
SECONDS:CAPTURE_STEM` (for example `27:stationary-1200`). They are explicitly
illustrative. Original inputs, exact camera mode, road grade, obstacle state,
simulation timestamps, and world-space calibration are absent, so they do not
establish exact distance, FOV, response latency, or visual parity.

Executable-recovered camera behavior, unresolved dependencies, and active
integration status belong in the parent chase-camera evidence ledger. Neither
this fixture nor its pre-change camera reference adds evidence for an original
algorithm.
