# M9 · Racing and rival AI in Rockport

## Play

Open **Run Rockport Races.cmd** or select **Race Testing Grounds** in Rockport Editor. Choose a mode, search by name or event ID, then select the event. Review its route and starting field, select difficulty and decide whether to keep event traffic and police. Use **Play** to drive. The editor applies the current setup to the play session. **Store setup in project** makes the selection part of the document. **Change event** returns to setup.

The commands below use the local installation under `NFS_MW_ROOT`. They read original data at run time. No original program, artist assets or route database are distributed with the Rust code.

```powershell
cargo run --offline --locked -p rockport-editor -- --race-grounds --event race_bin_15/15_2_1_sprint
cargo run --offline --locked -p nfsmw-drive -- --list-races
cargo run --offline --locked -p nfsmw-drive -- --race race_bin_15/15_2_1_sprint
```

| Control | Action |
| --- | --- |
| W / S, A / D or arrow keys | Accelerate, brake or reverse, steer |
| Space | Handbrake |
| Q / E | Downshift / upshift. Drag always uses manual shifting. Tap a steering direction once per lane change. |
| C in standalone, Modern Chase Camera in editor | Change chase camera |
| R in standalone, Restart race in editor | Restore the grid, participants, race clock and scoring state |
| Esc in standalone | Pause menu |
| AI telemetry in editor | Course overview, driver aim, speed, pedal inputs, progress, rank and current manoeuvre. Pause and step in 1/120 s increments to inspect an encounter. |

The playable car is the existing race BMW. Editable stock rival choices use the event's resolved preset models where available. For generic slots the defaults progress from GTI, RX8 and ECLIPSEGT to competition and supercar models by bin. The early fields can be much slower than the BMW. Try the same BMW in a rival slot for a closer equipment match. Tollbooth is solo. Other modes allow one to three rivals. These are local races. No career unlocks, cash awards, blacklist progression, multiplayer service or persistent changes to pursuit records are part of the scene.

## December follow-up

| Measure | Observed result |
| --- | --- |
| Connected routes and supported grid slots | 217 routes, zero unrestricted legs, 568 supported starts |
| Road closures | 751 original groups and 8,345 CARP rectangles. Zero same-level centreline intersections across 84,112 active rectangles or either layer of 69,266 displayed arrow modules |
| Isolated stock driver | The CORVETTEC6R reached the required gates in all 217 single-course trials. The FORDGT Easy regression cleared 10.2.1. |
| Final catalog sweep | 651 full-field starts at Easy, Normal and Hard with civilian traffic and police. 647 reached a result, including 403 player finishes and 244 losses before the finish. Four exceeded the test driver's no-progress limit. The strict test failed. |
| Remaining rival delays | Of 1,053 rival starts, 14 recorded delays of at least 20 seconds. Eight were still delayed at the end. The same models could traverse their courses in isolation. |
| Coverage limits | 217 events reached results at least once. The player completed 155 distinct events. The full sweep used preloaded collision and skipped GPU drawing. [Per-start records](M9-matrix-validated.csv) include stalls. |
| Visual checks | Two GPU throttle runs, 16 static Petersburg inspections and a [published reference comparison](M9-BARRIERS.md). Live capture from the installed original executable was denied. |

Rival and player controls still go through the vehicle solver. One earlier Lap Knockout failure had an eliminated Ford GT stopped on the course during subsequent laps. The race now clears the retired entry from contacts, sensors, audio, streaming focus and display after the field has moved away, preserving its pose and result for telemetry. On 1.3.1 Hard the longest measured delay fell from 204 s to 6 s across successive builds. Multiple changes were present in that comparison.

Thirteen routes now favour the through road beside the road 858 jump. All 39 starts there reached results. The [field report](M9-MATRIX.md) separates those improvements from the four remaining player stalls and lists the delayed rivals. The automated player finished 44 of 204 Tollbooth starts and 2 of 33 Drag starts. Time limits and severe collisions account for the other results in those modes.

## Evidence

The [barrier investigation and gameplay comparisons](M9-BARRIERS.md) cover event activation, the original two-layer arrow materials, animation, fixed-point placement and CARP collision. The [full-field validation](M9-MATRIX.md) records each event and difficulty with civilian traffic and police, including failures.

The [race data audit](M9-DATA.md) covers the installed files, hashes, field joins, grid arithmetic, speed scoring and character selection. The [rival investigation](M9-DRIVERS.md) records the vehicle roster, AI coefficients, five-sample curves, code addresses, independent steering decisions, road tests and failure cases.

I inspected the supplied PC image with REA's Ghidra provider and separately ran Ghidra 12.2 headless against the existing read-only analysis project using [M5Focused.java](../../tools/M5Focused.java). The executable SHA-256 is `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. Local evidence is in `target/m9-rea.json`, `target/m9-ghidra` and `target/m9-catalog/exports`. The REA target was closed and the investigation saved and reset. These observations cover static code and installed data. No live trace establishes frame-by-frame equivalence with original gameplay.

| REA record | Observed native path |
| --- | --- |
| `ev_988eec713d930549532fd3419df24b9867bad272707005f58031aa3057ae9ff1` | String search for race and AI symbols. Used to choose functions to examine. |
| `ev_829dcb090c7cd4f993b10d9f4de876c0320d1eb6656f71e1ba3773a96735b9ae` | Registration at `0x8841a0` points to the race AI action factory at `0x42ef20`. Road sampling at `0x778910`, steering at `0x42a390`, grip and acceleration data at `0x413ee0` and `0x43a9a0`. |
| `ev_deb20be583e1aa349c764ec18dce0f4fd9f3c696562fcc7aa7aeab53c71d81ae` | Lap override and NumLaps at `0x5fba00`. Participant stride 0x194 at `0x602c80`. Mode 5 camera enumeration at `0x60a7b0` with indexed values and time at `0x5dc790`. Remaining time at `0x5fe090` combines initial time, accumulated bonus and race clock with a zero floor. |
| `ev_50fc898f985685ddd0cc777a33f46c59598eb2681596896551edafd8bcb9a802` | Mode lookup at `0x5faa20`, field setup at `0x61dbe0`, difficulty and catch-up at `0x408e30` and `0x5ff990`, score penalty at `0x6007b0` and `0x5dc6d0`, traffic at `0x60dbd0`. |

## Implementation and open questions

| Phase | Implemented in the shared engine | Limits of the evidence |
| --- | --- | --- |
| M9.1 · Event data | 217 event definitions, 1,990 checkpoints, 197 cameras, 264 time bonuses, 194 drag traffic triggers. The VPAK reader joins classes, inherited fields, character arrays, presets, markers and barrier groups. | Includes intro, challenge, collector and test entries. The 23 additional reverse marker pairs are preserved in the importer. Only separately identified reverse events are individually selectable. |
| M9.2 · Director | The fixed-step [director](../../crates/rockport-runtime/src/racing/director.rs) holds the grid for three seconds, records progress and lap splits, orders racers, resolves ties using fractional crossing times and freezes results. Restart uses the existing Drive reset and physics spawns. | Countdown duration, crossing tolerance, ties and the decision to show unfinished rows at player finish are host rules. Other than Speedtrap, racing stops at player finish or retirement. |
| M9.3 · Rivals | The [controller](../../crates/rockport-runtime/src/racing/driver.rs) evaluates braking distances, apex and exit lines, side clearance, relative motion and walls. It can pass, defend, brake, back up and rejoin. Each rival advances a real Vehicle with its own installed stock attributes, body and wheel setup. | Independent tactics. A driver can still get wedged. No rival pose rewrites during play, grip boost, direct velocity change or speed multiplier for catching up. |
| M9.4 · Sprint | 53 definitions. Require all ordered gates and a forward finish crossing. Rank by progress, then crossing time for finishers. | The selected road is one interpretation of the sparse original anchors. |
| M9.5 · Circuit | 33 definitions. Includes the timing-line to grid interval, repeats every control each lap and records best lap. | Runtime native event overrides beyond imported fields are unresolved. |
| M9.6 · Lap Knockout | 20 definitions. One elimination per lap. After all but one survivor pass the line, the trailing driver retires. Equal-tick crossings use split time. | Retired cars brake physically. The session releases a retired car after it is over 160 m from the player and 25 m from active rivals. These distances are independent choices. |
| M9.7 · Speedtrap | 32 definitions. Add interpolated km/h once per camera, sort by score, deduct the event rate after the first finish and wait for outstanding scores. | Continuous deduction of 10 score units per second and a 60-second grace period are implementation choices. The original penalty calculation includes a finish estimate. |
| M9.8 · Drag | 11 definitions. Manual shift requests, shift cues, engine heat, lane requests through steering input, collision retirement and separate traffic triggers. | Shift bands, lane spacing, heat accumulation, severe-impact threshold and speed conversion are adaptations. Rivals use their automatic drivetrains. |
| M9.9 · Tollbooth | 68 definitions. Race against initial seconds and accumulated gate bonuses. A split exactly at the deadline counts. | The timer uses physics time. Course choice and the BMW's performance affect feasibility. |
| M9.10 · Difficulty | Character skill, boss flag, CatchUp and sampled difficulty tables affect the plan's braking and throttle commitment. Three driver styles vary braking margin, passing clearance and line choice. | The blending, gap signal, personality assignment, fallback car tiers and stock part levels are independent. Native upgrade selection and exact rubber banding remain unresolved. |
| M9.11 · Environment | [Course furniture](../../crates/rockport-runtime/src/racing/environment.rs) loads original event-specific arrow models, placement transforms, texture layers and CARP rectangles. All 217 routes clear the active wall segments at their road level. | Grid paint, timing posts and gantries remain independent geometry. See [material and rendering limits](M9-BARRIERS.md). |
| M9.12 · HUD | Existing driving font, overlay batch and minimap show rank, lap or progress, times, next gate, direction, wrong-way state, trap score, gear prompts, rival positions and results. Editor uses live simulation telemetry. | Independent layout. Rival voices reuse the existing spatial vehicle audio pool. Individual opponent engine banks are unresolved. |
| M9.13 · Police and traffic | Event defaults and explicit switches drive the existing civilian population and pursuit director. Forced heat and maximum heat are restricted to supported tiers. Vehicle contacts include rivals, player, police, civilian bodies and props. Bust or wreck ends the player's race. | Police target the player through ambient dispatch. Original event-specific dispatch density and a distinct pursuit targeting system for each rival have not been reconstructed. Drag triggers request a vehicle from the local model pool, subject to road and clearance checks. |
| M9.14 · Validation | See the checks below. | The data and static-road results have different scope from an uninterrupted streamed race. |

## Course reconstruction

The [connector](../../crates/rockport-runtime/src/racing/course/connect.rs) considers up to four directed lane projections per anchor. It scores complete chains using road cost, marker offset and orientation. The installed navigation network resolves named barrier groups once per event. If native transition rules disconnect a leg, a penalized unrestricted graph route is considered. The editor shows the fallback count. A camera more than 30 m from the first path becomes a supplementary routing anchor without becoming a mandatory checkpoint.

All 217 definitions now produce connected courses with **zero unrestricted legs**. The earlier 18 fallbacks across 12 Tollbooth events were resolved by distinguishing decks, preferring complete legal paths and using the inside of two junction profiles. The [marker and height audit](M9-DATA.md) describes those changes, the remaining 184.275 m horizontal finish offset in the developer test `race_bin_opm/20_2_2_habib_test` and other outliers. A path through every gate does not uniquely determine the original turns, shortcuts or route length. 46 definitions have no stored distance. Some circuit lengths disagree with the selected lap count. The scoring path uses actual connected distances and ordered gates.

## Reproducing the checks

From the repository root, set `NFS_MW_ROOT` to the directory containing the supplied PC data. The installed checks are opt-in because they open the local track, vehicle and language files. The director unit tests use small synthetic control planes and no installation.

```powershell
cargo test --offline --locked -p nfsmw-formats --test race_catalog -- --include-ignored
cargo test --offline --locked -p rockport-runtime --lib racing:: -- --include-ignored --test-threads=1
cargo test --offline --locked -p rockport-runtime --lib drive::race_field_tests -- --ignored --nocapture
cargo test --offline --locked -p rockport-runtime --test racing -- --include-ignored --nocapture
cargo test --offline --locked --workspace --lib --bins --tests --no-fail-fast
```

- The director tests cover missed controls, reverse travel, wrong elevation, interpolated finish order, multi-lap reset, last-car removal, equal-tick knockouts, one credit per camera, penalty duration, timer-boundary bonuses and Drag impact loss.
- The route walk traverses each road at one-metre intervals with the default field size. It checks every lap, every gate, every camera and the finish. This is a geometry and scoring test. It deliberately disables the time budget and supplies samples directly.
- Grid tests exercise 568 default car placements over 350 local sectors with the real wheel setups. All spawned. The raw grid anchor can be well above its road, especially on stacked sections. Ground probes run during initial placement only.
- The physical single-driver sweep passed all 217 gate sequences with a stock CORVETTEC6R on Normal, one lap per closed course. It excludes other cars, streaming and race clocks. The [driver report](M9-DRIVERS.md) also documents the original FORDGT Easy stall on 10.2.1 and the successful 263.5 s rerun.
- The six-mode field test preloads course collision, including event barriers. It drives the ordinary player interface with a test controller, using steering and pedals or gear shifts. All stock opponents, car contacts, the director and results HUD run in the same Drive session. It excludes traffic, police and GPU work. The separate parked-player test requires all three opponents to complete a Knockout lap and eliminate the player. The [catalog test](M9-MATRIX.md) enables both traffic and police on every start.
- The streamed ECS launch test loads the six selected event defaults, acknowledges sector readiness, holds for the countdown, pauses and resumes, supplies throttle, checks actual horizontal travel and progress, reads the HUD and mesh transforms, restarts and stops. The no-shift Drag run intentionally reaches engine failure.
- Remastered editor smoke runs for all six modes cover setup, 840 fixed ticks, telemetry, pause, resume, restart and stop. The Sprint camera check switches between Modern and Classic. Captures are local under `crates/rockport-editor/target/m9-*`. The smoke driver is stationary. The pursuit career file and loaded project remained unchanged.

## Measured runs on the supplied installation

All 24 selected runtime tests in the initial installed run passed. The following six runs used preloaded course collision and the default rival field. Times are simulation seconds at the player's crossing. The test controller issues ordinary analogue input. Human driving and original executable timings remain unmeasured.

| Event ID | Mode | Player time | Observed result |
| --- | --- | ---: | --- |
| `race_bin_15/15_2_1_sprint` | Sprint | 129.70 | First through the last gate |
| `race_bin_15/15_1_1_circuit` | Circuit | 158.45 | Won after two laps |
| `race_bin_15/15_3_1_knockout` | Lap Knockout | 189.13 | Survived three eliminations. In a separate run the parked player was eliminated after 110.9 s. |
| `race_bin_13/13_5_1_speedtrap` | Speedtrap | 122.47 | Won by score. The final rival crossed at 162.38 s. |
| `race_bin_09/9_7_1_drag` | Drag | 35.49 | Second behind the Lancer at 34.51 s. Two rivals totalled. |
| `race_bin_14/14_4_1_tollbooth` | Tollbooth | 141.00 | Finished inside 70 initial seconds plus two 45-second bonuses. |

### Follow-up checks

The final workspace run passed 699 tests, with zero failures and 228 ignored. The workspace count excludes the opt-in installation tests and full catalog runs. Ten existing editor warnings about floating-point type inference remain. Local outputs include `target/m911-workspace-final.log`, `target/m911-installed-final.log`, `target/m911-final-field.log`, `target/m9-post-streamed.log` and `target/m9-matrix-validated.jsonl`.

The 27 installed racing tests and four field tests passed after the route change near road 858. The geometry check covered all 217 events and inspected both visual layers and physical panels. The [scenery report](M9-BARRIERS.md) explains how the engine distinguishes stored bounds from model placement. A separate Normal CORVETTEC6R run completed all 217 isolated courses. The field suite reproduced the 5,041 m streamed Sprint wreck with seven civilian admissions, six patrol admissions and one pursuit.

The three streamed integration tests passed again after replacing the barrier renderer. In the six short sessions, five modes were in the racing state at nine seconds and the intentionally unshifted Drag run recorded engine failure at 4.2 s. These are startup and state-transition checks.

### Earlier streamed races, performance and regression coverage

The initial M9 workspace command passed 696 tests with zero failures. It skipped 221 opt-in or platform-dependent tests. Some of those were run separately with the installed files. The counts overlap. The format report describes the two pre-existing collision checks that require a different installation path.

The three tests in [the streamed integration suite](../../crates/rockport-runtime/tests/racing.rs) passed. In one run the mean CPU time inside session advancement was 0.35 ms per fixed step for Sprint, 0.08 ms for Circuit, 0.20 ms for Lap Knockout, 0.31 ms for Speedtrap, 0.23 ms for Drag and 0.11 ms for Tollbooth. The denominator includes the stationary countdown. These are short local development runs. The measurement excludes scene uploads and rendering, so it cannot predict frame rate, spikes or performance in every district.

Two additional headless observations used the normal streaming path with CPU acknowledgements instead of GPU uploads.

- **Sprint 15.2.1** ran with traffic, police and three opponents. Seven civilian admissions and six patrol admissions occurred over the run. Dispatch recorded one pursuit. The player reached 5,041 m and received a Wrecked result at 119.60 s. Reset restored the original grid and race clock. The test allows ambient dispatch and traffic to vary between runs.
- **Drag 9.7.1** ran with manual gear inputs and no lane changes. Three scripted civilians were admitted. The car totalled after 112.3 m at 4.66 s. Restart cleared the active civilian pool. This exercises the impact-loss path. The successful 35.49 s finish above used preloaded road collision and disabled traffic.

Local logs for reproduction are `target/m9-final.log`, `target/m9-installed.log`, `target/m9-streamed.log` and `target/m9-pursuit.log`. No full-graphics, full-distance run of every event and opponent combination has been completed.

### Refinements and remaining risks

1. Nearest-road selection originally lost connected paths at several junctions. Comparing multiple directed candidates, then adding the missed Speedtrap camera as a route constraint, resolved the disconnections and cut the 6.5.2 camera error from 474.552 m to 0.001 m horizontally.
2. A simple movement assertion initially counted falling through unloaded road sectors. The session now waits for support at the start, and the check requires horizontal movement and course progress. Two sloping rear grid slots required a wider vertical probe.
3. Crossing on the same fixed tick could leave a Knockout lap without an elimination. The director now compares the fractional crossing times. The full-route walk checks every configured lap with a complete default field, including simultaneous finishes.
4. The first 30-second Speedtrap grace period retired all three slower rivals in the test. Extending the period to 60 seconds allowed all three to finish and settle scores. This duration remains an independent choice.
5. Conservative automated driving ran out of time on Skyview & Campus near 5.4 km. A more aggressive test driver finished by holding the accelerator longer through bends. The test makes no changes to the player's vehicle attributes, the race time limit, bonuses or shipping AI. Other sampled Tollbooths, including 13.4.1 and 13.4.2, still defeated this driver. Timed completion of all 68 events is unverified.
6. The map now reserves separate space for 24 route dots and three rival icons alongside pursuit markers. The HUD places the next gate below the police strip when that strip is present.
