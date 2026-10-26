# M5 — original manual transmission integration

Interactive BMW driving now defaults to **manual**, with **Q downshift / E
upshift**. `--transmission automatic` retains the previous recovered automatic
mode. Reset preserves the selected mode. Suspension, tire forces, rigid-body
integration, camera, assets, collision guards and Rosewood boundaries are preserved.

## Evidence before replacement

The previous playable input had no manual action; native automatic selection ran
unconditionally. The recorded original game uses manual mode throughout, as
confirmed by the user. Bounded constructor/vtable/assembly analysis establishes
the fully manual path:

`InputPlayer6a8870 ->69ce20 ->404010.v0c/6af440 ->6a0aa0 ->6920d0`.

This bypasses **6af600**, which is an automatic-mode override with extra gates and
a 1.25-second override timer. Applying those restrictions to fully manual shifts
would be incorrect. Original `68d090` supplies the automatic-enabled mode gate.
See [native dependency evidence](manual-transmission-native-evidence.md), retained
Ghidra exports, assembly and hash-bound interface tables. Original files are
unchanged; REA timeouts were avoided with bounded standalone Ghidra.

| Replaced adapter | Verified integration | Expected result |
|---|---|---|
| Missing manual input |69ce20 target clamping and direct request before pedal helpers |Q/E select adjacent gears; first can select neutral; manual delta cannot leave reverse |
| Unconditional automatic dispatch |6af670 automatic-enabled gate, represented by a host mode selection |Manual holds the selected gear at high RPM; timers/candidates continue updating |
| Raw-crank HUD RPM |6927a0 per-update slew-bound/blend ->Engine+180 ->6a03a0 ->59eb30 |Needle uses recovered display state while physical RPM remains unchanged |
| Assumed8500 HUD range |6f1584..159a supplies limiter8500/domain9500 to59eb40 |569730 selects original10000_LINES_00, matching the recording's dial markings |
| Previously unreachable manual neutral divisor |6af7f2..6af821 passes neutral condition to66bb00 |Neutral uses original0.175 divisor for this BMW, with zero drivetrain output |

The shared setter changes gear and ratio-dependent shift timer immediately and
opens a coupled clutch. It does not overwrite engine/coupled/wheel angular speed.
Higher-gear clutch engagement remains the original 0.25 seconds; low-gear 0.05 seconds.
Requests during an existing transition remain accepted; an already timed clutch
is preserved. No guessed RPM threshold, debounce timer, torque-cut pause, RPM
animation or suspension adjustment was added.

Keyboard presses are queued until a fixed tick consumes each action once; OS
auto-repeat is ignored, and focus/reset clears pending actions. This physical
keyboard adapter uses the user's Q/E mapping. Original physical-key repeat,
simultaneous-action aggregation and profile/menu persistence are not recovered.

## Comparison with the recording

[Original video analysis](gameplay-video/README.md) retains the recording SHA,
267 one-second frames and thirty 0.1-second samples around the first shifts.
Displayed transitions are bounded to **(32.3,32.4]1->2** and **(33.9,34.0]2->3**.
Original key-actuation times are absent: these intervals cannot establish input
latency or be used as a synthetic shift delay.

`--manual-shift-scenarios DIR` exercises the actual playable input/physics path
on the existing bounded diagnostic floor. Actual full-throttle warmup reaches
the vicinity of the recorded shift speeds, holds first at high RPM, and requests
the same two gear changes. No engine/wheel/body state is injected. The trace
records physical RPM separately from native display RPM, clutch state, shift
timers, wheel angular speeds/forces/loads/compression and brake torque. Ten GPU
frames show request and response states. This fixture does not expand Rockport.

The first raw-RPM integration already changed gear before RPM settled, but its
HUD exposed physical crankRPM. Comparison led to the original Engine+180 filter
dependency and corrected range input. That earlier trace/captures are preserved
under `manual-transmission-raw-rpm-baseline`; final traces/captures are under
`manual-transmission-current`. `video-comparison.json` contains actual measured
Rust speeds/RPM values rather than claiming identical initial conditions.

The original needle remains high briefly after the visible gear change and then
falls. [Pixel-only measurements](gameplay-video/details/original-needle-pixel-measurements.csv)
and their [review overlay](gameplay-video/details/needle-measurement-check.jpg)
retain that observation. They are specific to the inspected1280x720 HUD ROI;
pixel scores/angles are not original engine telemetry. The native filter and
10000 dial now provide the correct ordinary display path for further comparisons.
Exact needle trajectories, clutch torque and timing are not established as equal:
road, throttle timing, initial wheel/crank state, original update cadence and an
alternate HUD interface remain unresolved. No fitted delay hides a difference.

The [labeled comparison sheet](manual-transmission-current/shift-video-contact-sheet.jpg)
shows a remaining discrepancy: Rust's needle falls earlier in this full-throttle
flat fixture. At the first request, physical RPM is 8498.16 before / 8355.48 after
one tick; native display RPM is 8426.04 after that tick and 7601.04 after another 0.1 s.
The original needle stays near its high-RPM orientation between 32.4 and 32.5 s.
These unmatched traces do not establish a clutch fault or justify adding a delay.
Rust requests occur near 80.07 and 131.06 km/h, versus approximately 79/78 and 128 km/h
in the adjacent original samples. They are comparable reference conditions,
not identical states or a time-aligned original input replay.

## Validation and remaining scope

Regression logs are `manual-transmission-final-*.log`. Installed-asset scenarios
check high-RPM gear retention, both video-reference upshifts, rapid requests during
transition, top-gear rejection, downshift, first/neutral transitions, zero neutral
drivetrain torque, reverse rejection, existing pedal direction changes and reset
mode persistence. Separate setter checks verify unchanged angular speeds and
preserved timed clutch state. Renderer tests cover action queue/hold/repeat/clear.

Final results: **186 workspace tests passed**, **11 installed-asset drive tests
passed**, strict workspace/all-target Clippy and formatting passed, and the
existing bounded Rosewood simulation/reset checks passed. **Ten GPU-rendered
manual-shift frames** were generated and inspected. These are screenshots,
not graphics-debugger command-stream dumps. Source hash identity is retained
in the refreshed evidence index.

The 12 pre-existing body-roll CSVs compare byte-for-byte with the new automatic
fixture; the comparison is retained in
`manual-transmission-roll-regression/comparison.json`. The installed roll test
also checks four-wheel contact, travel, left/right lean and renderer quaternion.

Still isolated or incomplete:6af600 automatic Q/E override, owner restriction-byte
writers/semantics, override interfaces, menu/profile persistence, original input
repeat/aggregation, shift audio/events, alternate694080 HUD RPM feed, localized
HUD-language selection, radial shift/redline effects and exact original cadence.
The recovered native routines are active in the declared ordinary owner context;
this is not complete original transmission or handling parity. M5 stays in progress.

## Run and reproduce

Build once, then use `Run Rosewood Free Roam.cmd`; interactive mode is manual.
Direct PowerShell commands from the repository root:

```powershell
cargo build -p nfsmw-drive --offline
.\target\debug\nfsmw-drive.exe --game-root "D:\NFS MW\Need for Speed Most Wanted 2005" --rosewood --transmission manual --capture-dir analysis/m5/manual-user-captures
.\target\debug\nfsmw-drive.exe --game-root "D:\NFS MW\Need for Speed Most Wanted 2005" --rosewood --transmission automatic
.\target\debug\nfsmw-drive.exe --game-root "D:\NFS MW\Need for Speed Most Wanted 2005" --manual-shift-scenarios analysis/m5/manual-transmission-current
python tools/compare_m5_manual_shifts.py analysis/m5/manual-transmission-current/manual.csv --output analysis/m5/manual-transmission-current/video-comparison.json
```

W accelerates; S brakes then reverses through the existing native pedal adapter.
Q/E work in manual mode; R resets while keeping mode. Scripted/map/roll/low-speed
fixtures retain their declared automatic defaults; the manual fixture explicitly
selects manual. F12 captures the HUD and complete vehicle telemetry when a capture
directory is supplied.
