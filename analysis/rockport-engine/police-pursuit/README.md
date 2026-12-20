# Original pursuit capture and Rust replay

The capture used `C:\NFS MW 2005\speed.exe`, SHA-256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`, during a player-driven pursuit on December 5, 2026. Starting the executable with its own directory as its working directory allowed the installed game to load. The installation includes its existing widescreen and D3D components.

## Identifying a cruiser

Ghidra shows `0x8842a0` registering the `AIVehicleCopCar` factory at `0x43d2c0`. The factory allocates 0x7ac bytes and calls `0x43d270`. After its base constructor returns, instructions at `0x43d27d` and `0x43d28a` install the concrete primary table `0x892560` and command table `0x892480` at object offset +0x4c. An initial capture filtered on the base constructor's tables and missed the active cruisers. Repeating the observation on the derived table picked up four units and their actual pursuit actions. The original executable's image base is 0x400000. The CSV files store command table addresses relative to the image base.

## Captured fields and coverage

The user drove a pursuit while the recorder ran. Each recorded target is the entity the sampled officer's action selected at that instant. The probe identifies the cop class. It does not distinguish the player's target interface from another vehicle's interface.

| File | Observation |
| --- | --- |
| [Original off-road action](original-offroad.csv) | 141 distinct position samples across four police commands invoking `0x420400` from `0x427040`. The position/target pair and target velocity come from `0x420473`. Unit velocity is the last value from `0x42752d` on the same command. The 51.735 s between first and last samples includes intervals in other actions. The original action name describes code dispatch and can occur while both cars are on asphalt. |
| [Original road and pedal samples](original-road.csv) | 132 rows, 33 per cruiser. The signed speed, requested speed and previous completed signed pedal come from `0x42a17e`. Position, target and submitted destination come from `0x4142b0`. Timestamps distinguish a fresh road pose from a previous pose carried into a pedal report. A negative signed pedal selects brake. |
| [Original speed-request calls](original-speed-request.csv) | 32 naturally executed calls to `0x40a5e0`. Every return site was `0x427304` in the pursuit action. The original request, measured speed, cap, acceleration and step are recorded on entry and the resulting request on return. |
| [Original pedal calls](original-pedals.csv) | 24 consecutive calls each for command tables 0x492480 and 0x492640 (RVA). Only the first table is used in the police replay. The before/after fields are the signed accumulator across the same invocation. Each measured call took the normal forward controller path. |

Native timestamps are wall-clock milliseconds since each individual probe loaded. IDs are local to each probe. Coordinates and velocities in the original CSVs use native XYZ. Native pedal and speed-request intervals come from the game, independent of the observer clock. The off-road magnitude and gap columns use the Euclidean norms of the captured vectors. The road gap uses the position and target measured together at `pose_ms`. At the last road report, 16.534 s after loading that probe, it had observed 496 Think calls, 3,968 pedal calls, 427 road-pose calls filtered to concrete cop vehicles and 27 process-wide off-road entries. The four vehicles each contributed 992 pedal calls. Road counts cover the current capture window and can include multiple callbacks per unit. The capture had a 256 KiB message retention limit. The observer saved intermediate samples and deduplicated repeated last-known poses. These files cover the observed intervals only.

To repeat, verify the executable hash, launch from the install directory, start an active pursuit, and use REA to attach to that game PID. Load the [road](road-probe.js), [off-road](offroad-probe.js), [pedal](pedal-probe.js) and [request](speed-request-probe.js) observers, then collect status and close the session. These scripts sample game-produced inputs, state and outputs. The checked-in road observer also logs the owner-mode flag, cornering inputs and effective gain. The close-action observer also logs both navigator points and the assigned formation offset. These extra fields were added after the original session and are available for repeat captures. Their instruction locations were checked statically. The retained REA status for the combined capture is `ev_e90d4627b743ef2bc6ffd023eeb488ccfc9cbea03e4dfe043f757ee5a5f0a005`. Earlier status `ev_804713f232de069f98cd4c9370d42e029e4c6e29df061d349818644920dac93b` includes the beginning of the sequence.

## Control replay

`cargo test --offline -p rockport-runtime --lib replay_live_original_pursuit_controls -- --nocapture` runs the Rust controller functions on captured inputs. The 32 speed requests match exactly at f32 precision. Four frames initialize the pedal history, then the cop's next 20 signed outputs match within 0.000002742 on this host. The test seeds the observed initial pedal once after warm-up and integrates subsequent samples in sequence. The live request calls supplied approximately 0.13333 s per update. The measured forward pedal calls in this 24-frame sample supplied 0.00427–0.00667 s.

## Rust ambient baseline

[Baseline telemetry](rust-baseline.csv) uses an independent five-second lane 10068 getaway. The officer starts at 9 m/s, the target starts 24 m ahead at 14 m/s, and the player controller then tries to hold 14 m/s. Sampling is every 60 of the 120 Hz physics ticks. The first reported point follows the first physics step and is labeled zero for elapsed time since that point. The baseline peaked at 21.1 m/s and came within 10.4 m. The original traces above came from a freely driven pursuit with higher and varying target speeds. Cross-run speed peaks alone would conflate the controllers with those different initial conditions.

## Replaying the recorded road interval

In the seven samples from 305096 to 308031 ms, cruiser 0 follows the measured target from a 49.09 m gap down to 16.99 m. The [integrated replay](rust-recorded-pursuit.csv) supplies the original target trajectory to the Rust controller. The [command isolation replay](rust-original-commands.csv) additionally supplies the sampled original aim and requested speed. Both runs use the same controller output adapters, stock tire and acceleration physics, and streamed road geometry. They linearly interpolate recorded inputs between observations and step the body at 120 Hz.

The initial lane is 9800 in sector 1351. The test preloads the sectors around the midpoint of the interval. The workspace uses ZYX for native XYZ road coordinates. Across all 141 captures this mapping put 135 observations within 10 m of the original raw straight road chords. The original cruiser point is consistently 0.86–0.87 m above the reconstructed road across the seven samples. The replay initializes the normal road-level Rust chassis reference, applies the observed velocity and uses the initial measured vertical reference difference when comparing positions.

The capture supplies positions, velocities, aims and requests. It leaves trim, exact heading relative to velocity, engine speed, gear, suspension compression, initial controller history and active team assignment unknown. The replay uses installed COPMIDSIZE handling, third gear (the lowest stock gear below its limiter at 43.03 m/s), initial heading along velocity, zero initial angular velocity, a trail order, and Heat 2. The target follows the observed trajectory and uses the installed BMW capability curve. No other cars participate in the Rust replay. Native timestamps determine the nearest Rust physics tick. The original aim samples are previous commands observed at action entry.

| Run at the final sample (2.933 s) | Speed (m/s) | Gap (m) | Position error (m) |
| --- | ---: | ---: | ---: |
| Original game | 51.60 | 16.99 | 0 |
| [Rust before obstruction and road-edge corrections](rust-before-avoidance.csv) | 5.19 | 104.31 | 87.45 |
| [Rust with recovered controller](rust-recorded-pursuit.csv) | 50.58 | 29.36 | 12.38 |
| [Rust with recorded commands](rust-original-commands.csv) | 52.30 | 21.49 | 4.50 |

The earlier integrated run braked and turned away within 1.47 s. Correcting the physical visibility queries, navigation projections and obstruction response kept the vehicle in pursuit through the measured bend. Even with the original aim and speed requests, differences in measured speed, body placement and initial conditions accumulate into several meters of gap error. Both physical replays assert forward motion at every sample, a closing gap, and final position and speed errors below 15 m and 5 m/s respectively. Those thresholds check this fixture.

The [same-state comparison](rust-original-states.csv) repeats the controller calculation at the recorded cop and target poses. It interpolates both rigid bodies' positions and velocities and estimates heading from velocity. Only the controller's internal state advances between those observations. This exposes divergence in requested speed and aim without accumulated trajectory error. Bearings are unsigned horizontal angles between velocity and aim. `aim_difference_deg` compares the two actual aim directions. Think phase, the exact original tire slip angles and prior action history remain unobserved.

The [four-cruiser comparison](rust-four-cruiser-states.csv) takes each unit's longest sequence with less than 650 ms between recorded poses. Those sequences span 10.938, 7.736, 13.204 and 4.658 seconds. Each begins with an initialization pose, leaving 75 decision comparisons. All 75 selected the recorded close-pursuit action. The median absolute speed-request difference was 1.35 m/s and the median aim difference was 2.78°. The ranked navigator reduced the worst aim difference from 91.73° to 65.50°. The largest remaining error occurred at 327638 ms for unit 2, where Rust requested 11.11 m/s and the game had requested 31.03 m/s. These comparisons give all four vehicles the same stock COPMIDSIZE profile and follow order. Their actual trims, formation offsets, neighbouring traffic and in-flight navigator buffers were absent from the capture.


From PowerShell 7 in the repository root, run the following command to reproduce all five installed-asset CSVs in a separate directory.

```powershell
& './analysis/rockport-engine/police-pursuit/replay.ps1' -GameRoot 'C:\NFS MW 2005' -OutputDirectory 'target/replayed-pursuit'
```

The seven original timestamps remain aligned across both trajectory replay files. [Updated ambient telemetry](rust-ambient.csv) records the separate lower-speed fixture in the same format as the baseline. On the tested build the cruiser peaked at 31.4 m/s and came within 5.2 m. The target was traveling 24.1 m/s at 4.0 s after the cruiser reached it. Both vehicles' speeds reflect that interaction.
