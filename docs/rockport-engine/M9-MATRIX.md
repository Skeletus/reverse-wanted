# M9 installed race validation

Each full sweep drives the 217 catalog events at Easy, Normal and Hard. A race may have a valid result even if the player fails to finish. A stalled pilot, invalid pose or incomplete race is reported separately. These are observations of the Rust implementation on the supplied installation. They cannot establish parity with the original executable.

## Final catalog sweep

**647 of 651 starts reached a result. The strict test failed on four stalled starts.** All 217 events reached a result on at least one difficulty. The [final table](M9-matrix-validated.csv) keeps each attempt, including failures. It comes from one sweep on the revised route selection with the shorter narrow-road retry. No result is substituted from an earlier run.

The automated player crossed the finish 403 times across 155 distinct events, winning 387 times. The other 244 results were 160 time expirations, 31 Drag impacts, 36 wrecks and 17 arrests. Only 2 of 33 Drag starts and 44 of 204 Tollbooth starts were finishes. A terminal result verifies that the director can resolve the run. It does not establish that the pilot can finish the event, or that the event is balanced.

| Mode | Events | Starts | Results | Player finishes | Events with a finish | Wins | Stalls | Rival starts | Rival delays ≥20 s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Sprint | 53 | 159 | 157 | 141 | 53 | 132 | 2 | 333 | 5 |
| Circuit | 33 | 99 | 97 | 83 | 32 | 79 | 2 | 219 | 4 |
| Lap Knockout | 20 | 60 | 60 | 47 | 20 | 47 | 0 | 180 | 2 |
| Speedtrap | 32 | 96 | 96 | 86 | 31 | 83 | 0 | 246 | 3 |
| Drag | 11 | 33 | 33 | 2 | 1 | 2 | 0 | 75 | 0 |
| Tollbooth | 68 | 204 | 204 | 44 | 18 | 44 | 0 | 0 | 0 |
| **Total** | **217** | **651** | **647** | **403** | **155** | **387** | **4** | **1,053** | **14** |

| Difficulty | Starts | Results | Player finishes | Wins | Stalls | Rival delays ≥20 s | Pursuits |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Easy | 217 | 216 | 135 | 134 | 1 | 8 | 90 |
| Normal | 217 | 216 | 133 | 129 | 1 | 4 | 89 |
| Hard | 217 | 215 | 135 | 124 | 2 | 2 | 84 |

All starts admitted civilians and police. The 58,696 civilian admissions include 218 of 582 configured trigger opportunities. There were 6,273 patrol admissions and 263 pursuits in 227 starts. No setup, countdown, restart, invalid-pose or overall time-budget failure was recorded.

### Route changes and delays

Thirteen events used the [revised line around the road 858 drop](M9-DATA.md). Across their 39 starts, results rose from 37 to 39, finishes from eight to eleven and wins from seven to ten compared with the third sweep. Among their 45 rival starts the count of delays of at least 20 seconds fell from seven to one, with none still pending. Sprint 3.2.1 Easy and reverse Circuit 5.1.1 Hard changed from stalls to victories. On reverse Sprint 8.2.1, Easy and Normal changed from wrecks to wins, while Hard changed from a win to a wreck. No previously resolved start stalled. The shorter reverse manoeuvre also changed between full sweeps.

| Player stop | Difficulty | Metres | XYZ | Race time (s) | km/h |
| --- | --- | ---: | --- | ---: | ---: |
| `race_bin_01/4_2_1_sprint` | Hard | 7,150 | 4654 28 −1016 | 262 | 17 |
| `race_bin_07/16_1_1_r_circuit` | Easy | 1,289 | 1424 105 325 | 73 | 0 |
| `race_bin_07/16_1_1_r_circuit` | Normal | 1,299 | 1415 106 318 | 70 | 0 |
| `race_bin_opm/20_2_2_habib_test` | Hard | 67 | 3898 22 −763 | 42 | −5 |

Of 1,053 rival starts, 228 finished, 177 retired and 648 were still active at the stop. Fourteen rivals experienced a delay of 20 s or more. These eight were still delayed at the end.

| Event | Difficulty | Rival | Metres | Pending seconds |
| --- | --- | --- | ---: | ---: |
| 1.1.1 Circuit | Easy | CORVETTEC6R | 3,335 | 953 |
| 4.2.1 Sprint | Easy | BMWM3GTRE46 | 7,097 | 147 |
| 3.1.2 Circuit | Normal | DB9 | 5,185 | 100 |
| 3.1.2 Circuit | Hard | DB9 | 5,185 | 110 |
| 3.3.1 reverse Knockout | Easy | CORVETTEC6R | 4,839 | 609 |
| 3.3.1 reverse Knockout | Easy | FORDGT | 4,837 | 607 |
| 16.1.1 reverse Circuit | Normal | VIPER | 1,294 | 35 |
| Habib test | Hard | CORVETTEC6R | 57 | 34 |

I repeated all eight delayed rival cases using their stock models and listed difficulties, plus the four player stops using the stock BMW and the Hard planner. All twelve single-course checks finished. These tests use the first rival slot, one traversal and direct AI inputs. They omit the rest of the field, police, traffic, later laps and the player's pedal adapter. They establish that a clear path exists for those cars. They cannot diagnose the cause of each field delay. The two DB9 delays occurred after 5,185 m on a 4,909 m circuit, beyond the distance of the isolated check.

The nine-worker run took 564.04 s with other validation running. The harness recorded 17,085,894 fixed ticks including countdowns and 140,338 seconds on race clocks. Summed worker time in the driving loop was 3,005.80 s, or 0.176 ms per tick. Per-start mean tick times had a median of 0.149 ms and a 95th percentile of 0.287 ms. This excludes GPU rendering and ordinary sector streaming.

## Third catalog sweep

The [third sweep records](M9-matrix.csv) predate the shorter reversing manoeuvre and the change to the route past road 858.

**645 of 651 starts reached results. The strict test failed on six stalled starts.** Every one of the 217 events reached a result on at least one difficulty. The player finished 400 times across 155 distinct events, winning 384 times. The other 245 director results comprised 160 time expirations, 31 Drag crashes, 37 wrecks and 17 arrests. The sweep recorded no preparation, countdown, pose, restart or overall time-budget errors.

| Mode | Events | Starts | Director results | Player finishes | Events with a finish | Wins | Stalls | Rival starts | Rival delays ≥20 s |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Sprint | 53 | 159 | 156 | 139 | 53 | 130 | 3 | 333 | 5 |
| Circuit | 33 | 99 | 96 | 82 | 32 | 78 | 3 | 219 | 9 |
| Lap Knockout | 20 | 60 | 60 | 47 | 20 | 47 | 0 | 180 | 2 |
| Speedtrap | 32 | 96 | 96 | 86 | 31 | 83 | 0 | 246 | 3 |
| Drag | 11 | 33 | 33 | 2 | 1 | 2 | 0 | 75 | 0 |
| Tollbooth | 68 | 204 | 204 | 44 | 18 | 44 | 0 | 0 | 0 |
| **Total** | **217** | **651** | **645** | **400** | **155** | **384** | **6** | **1,053** | **19** |

| Difficulty | Starts | Director results | Player finishes | Wins | Stalls | Rival delays ≥20 s | Pursuits |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Easy | 217 | 215 | 133 | 132 | 2 | 10 | 91 |
| Normal | 217 | 216 | 132 | 128 | 1 | 4 | 92 |
| Hard | 217 | 214 | 135 | 124 | 3 | 5 | 84 |

The pilot won only 11.7.1 among the Drag courses, on Easy and Normal, using 19 lane taps over 1,885 m on each. The other 31 races ended in impacts. The pilot ran out of time on 160 Tollbooth starts. These outcomes leave player completion unverified on a substantial portion of the catalog. They also limit what can be concluded about late-race opponent behavior. Difficulty is not isolated from traffic history or the pilot’s driving.

Of the 1,053 rival starts, 229 crossed the finish, 177 had a recorded retirement and 647 were still active when the director or harness stopped. Nineteen rivals had a sampled delay of at least 20 s. Twelve active rivals still had a delay at least that long at the end. All starts admitted civilian traffic and patrols. The totals were 57,857 civilian admissions, 6,224 patrol admissions and 267 pursuits in 231 starts. Only 218 of 582 configured civilian triggers fired across the starts. Early terminations and admission checks both constrain this count.

### Stalls requiring review

These are the six non-results. Metres are projected distance including previous laps. Time and position are measured when the test stopped. Signed speed can be negative during a recovery.

| Event | Difficulty | Metres | XYZ | Race time (s) | km/h |
| --- | --- | ---: | --- | ---: | ---: |
| `race_bin_01/4_2_1_sprint` | Hard | 7,150 | 4680 24 −1021 | 257 | −4 |
| `race_bin_02/5_1_1_r_Circuit` | Hard | 8,928 | 3118 19 −566 | 250 | 0 |
| `race_bin_03/3_2_1_sprint` | Easy | 3,672 | 2786 89 −2347 | 168 | 0 |
| `race_bin_07/16_1_1_r_circuit` | Easy | 1,289 | 1424 105 325 | 73 | 0 |
| `race_bin_07/16_1_1_r_circuit` | Normal | 1,299 | 1415 106 318 | 70 | 0 |
| `race_bin_opm/20_2_2_habib_test` | Hard | 67 | 3898 22 −763 | 42 | −5 |

Relative to the preceding full sweep, all 19 previously stalled starts reached results. Six different starts stalled. The third sweep included clearance of retired rivals, earlier braking in narrow bends and a corrected test-pilot pedal mapping. On 1.3.1 Hard the player and three rival delay maxima went from 35, 204, 187 and 6 seconds to 1, 1, 3 and 6. On 7.2.1 the car wrecked on Easy and Normal and completed 7,965 m on Hard.

### Later narrow-road recovery revision

The [separate 66-start table](M9-matrix-narrow.csv) covers a later change to repeated reversing on narrow roads. It includes all 22 events with a non-result or any slot’s sampled or pending delay of 20 seconds or more in the third catalog sweep. All three difficulties were driven on each. The director outcome stayed the same for each start, with 60 results, 41 player finishes, 37 wins and the same six stalls. Among these 120 rival starts, delay counts rose from 19 to 20, with 13 still pending. The additional case was slot 1, BMWM3GTRE46, on 4.2.1 Easy, where the delay increased from 7 to 146 seconds. See the [driver investigation](M9-DRIVERS.md) for isolated trials and the two later recovery experiments that were removed.

### Measured cost

The third sweep took 708.54 seconds on seven concurrent workers while other development and validation jobs ran. The 17,005,251 fixed ticks included 139,666 seconds on race clocks plus countdowns. Summed driving-loop wall time across workers was 3,158.74 seconds, averaging 0.186 ms per tick. The median of per-start averages was 0.159 ms and the 95th percentile was 0.340 ms. These are per-start averages, so individual tick spikes remain unmeasured. System-wide memory samples reached 26.6 GB out of 33.6 GB during concurrent work. They do not isolate the race process. The project pursuit-career file retained its original SHA-256 digest across the sweeps.

## Earlier runs and changes

The first six-event pilot used an independent session for each of 18 starts. All reached results. The Drag pilot applied full throttle and upshifted without changing lanes. It totalled at 112 m in all three runs of 9.7.1. A second pilot covered 54 starts on 18 tracks. It exposed two player stalls and one off-road descent below −100 m by slot 1 on 3.2.1 Hard. The preloaded collision radius grew from 100 to 175 m for the catalog sweeps. Neither the precise cause of the descent nor its behavior with ordinary streaming has been established.

The first catalog sweep included the installed event colliders, real civilian and police populations and all suggested rivals. It took 389.10 s with seven workers. Of 651 starts, 626 reached results, 383 finished the course and 25 hit the player delay limit. Across 1,053 rival starts, 52 recorded delays of at least 20 seconds. The pilot used a simple civilian projection for Drag lane taps and ignored civilians on other routes. All 33 Drag starts ended in impacts. This earlier sweep is excluded from the table.

The first sweep exposed repeated delays near the ramp at (2887, 35, −463) on 1.1.1 and 1.5.3. A separate cluster near (726, 155, −2229) affected 8.2.2, 1.5.2 and 9.5.2. All three starts on 8.2.2 had stopped there. Route selection now prefers a connected main road at the affected shortcuts. The driving controller also received wall recovery changes, and the test pilot gained awareness of ambient vehicles. Several variables changed together. A difference between sweeps cannot be attributed solely to difficulty or one fix.

The [second catalog sweep](M9-matrix-prior.csv) took 488.61 s. It logged 632 director results, 380 player finishes and 19 stalls. Of 1,053 rival starts, 37 had a delay of at least 20 s and 13 still had a delay of that length at the end. The pilot finished 8.2.2 on all three difficulties, covering 9,373 m with no delay over three seconds in the field. It also won all three starts on 1.5.3. On Drag 11.7.1, it crossed the finish in first place on Easy and Normal. The other 31 Drag starts ended in collisions. Sprint 7.2.1 was the only event with no result at any difficulty. The player stopped at 966 m near (2412, 249, −4538) in all three runs.

| Mode | Second sweep starts | Director results | Player finishes | Stalled starts |
| --- | ---: | ---: | ---: | ---: |
| Sprint | 159 | 153 | 139 | 6 |
| Circuit | 99 | 96 | 78 | 3 |
| Lap Knockout | 60 | 50 | 36 | 10 |
| Speedtrap | 96 | 96 | 86 | 0 |
| Drag | 33 | 33 | 2 | 0 |
| Tollbooth | 204 | 204 | 39 | 0 |
| **Total** | **651** | **632** | **380** | **19** |

### Recovery check between the second and third sweeps

The [48-event recovery sample](M9-matrix-recovery.csv) repeats all three difficulties after narrowing a wall-contact recovery condition. Selection includes every event with a non-result or a sampled or pending delay of at least 20 seconds in any slot. It also includes the two driver regression cases `race_bin_04/5_5_2_r_speedtrap` and `race_bin_07/7_2_3_p2p`. The tests retained the previous pilot and preceded the retirement and narrow-bend changes.

Across these same 144 starts the count of director results rose from 125 to 128, player finishes fell from 86 to 85 and rival delays fell from 37 to 26. Fourteen previously stalled starts reached results, eleven previously resolved starts stalled and five stalled in both runs. These samples overlap the main matrix and must be kept separate from its totals.

## Scope

The [installed matrix test](../../crates/rockport-runtime/src/racing/matrix.rs) prepares Race Testing Grounds from a document with the selected event and its full suggested field. Both traffic and ambient police are enabled on every start, including events with different default settings. Tollbooth has no rivals. The configured opponents, transmission, checkpoints, scripted civilian triggers and lap counts use the same code as the editor.

- The test uses the production 120 Hz driving loop, shared tyre and contact solver, opponent controllers and race director. It reads grid order from race status and classifications from the HUD. It checks the participant count, agreement between completion and the results HUD, and the player’s grid position and three-second countdown after each restart.
- The test loads static sector collision within 175 m of the course samples. The ordinary collision-world replacement retains the event geometry. Camera presentation, civilian population and police dispatch are polled every 12 ticks. The existing admission clocks, pool limits, visibility tests, pursuit thresholds and contact responses still apply. Police are never forced to start a pursuit.
- The simulation skips render uploads and mesh streaming. It does not validate long-range prop residency, sector handoffs, audio, draw calls, frame pacing or off-course travel beyond the loaded area. The separate [streamed integration suite](../../crates/rockport-runtime/tests/racing.rs) covers startup and streaming.
- The [test pilot](../../crates/rockport-runtime/src/racing/tests.rs) issues ordinary steering, brake and throttle inputs. It uses the BMW’s attributes and a Hard line planner regardless of the selected opponent difficulty. It sees current rivals plus the preceding tick’s civilian, trailer and police obstacle snapshot. In Tollbooth it aims 20 m/s above the cautious planner’s target when travelling forward. Drag converts lateral requests into lane taps at least 0.30 s apart. It requests an upshift above 93% of the RPM limit or a downshift below 44% in gears above first, at least 0.40 s between requests. No vehicle position, speed, grip or scoring state is written by the pilot.
- From the third sweep onward, the pilot distinguishes a planner brake demand from an explicit reverse request. At speeds below 2.5 m/s, holding only the player brake key can select reverse in [the native pedal adapter](../../crates/nfsmw-vehicle/src/native_input.rs). For a low-speed stop the pilot releases the pedals for idle braking, or presses the forward key when backing up faster than 0.5 m/s. It holds the brake key when the planner explicitly requests reverse.
- Each event gets one fresh session followed by two production restarts. Difficulty rotates with the event’s zero-based position in the sorted catalog, cycling Easy, Normal and Hard. The only change between starts made through a test hook is opponent difficulty. Restart preserves session time and population history, so these are not identical traffic seeds. The table gives the order and whether preparation was fresh. A setup error or invalid pose forces a fresh attempt for the next difficulty.

## Reading the table

Each row describes one launch. The first columns contain the package ID, mode, difficulty, attempt order and whether the session was fresh. The status fields distinguish the following cases.

| Stop | Interpretation |
| --- | --- |
| `result` | The director reached a terminal phase. The player’s finishing time is populated only after an actual finish. |
| `stalled` | The player went at least 35 seconds without advancing its recorded progress by more than 10 m. The harness stopped that attempt. Tollbooth and Speedtrap are allowed to run to their own time rules. |
| `timeout` | The tick budget expired. The budget is 80 seconds plus the ceiling of total route metres divided by 14 m/s, including every lap. |
| `grid` | The countdown was still active at the 11-second sample. |
| `invalid_pose` | A one-second sample had a nonfinite position, speed or distance, or a vertical coordinate below −100 m. The error column identifies the slot and race time. |
| `error`, `panic` | Preparation or a runtime assertion failed. The next attempt starts fresh. |

`seconds` is race time, excluding the countdown. `course_m` is the sampled route length for one lap. `progress_pct` is the HUD fraction. `gates` counts controls including the finish. `cameras` and `passed` describe the Speedtrap cameras. `scripted` counts authored traffic triggers and `triggered` counts successful trigger admissions. `civilians` includes ambient and scripted admissions. `patrols` and `pursuits` count ambient deployments and pursuit starts. Admissions count spawns, so a recycled car can count more than once.

The slot groups `s0` through `s3` follow grid order, with the player first. Empty groups indicate a smaller field. Each slot records name, rank, outcome or current action, crossing time, score, lap, number of controls passed this lap, cumulative projected metres, signed speed and final XYZ in engine coordinates. For most modes the director stops when the player resolves. A rival still driving at that instant has an action and no finish time. This says nothing about whether that rival could eventually finish.

Once per simulated second, the harness checks each active car’s high-water mark. Progress beyond the previous mark by more than 10 m resets its delay clock. `delay_s` gives the longest sampled interval, rounded to seconds. `delay_xyz` gives the position at the end of that interval if it lasted at least 20 rounded seconds. The same threshold flags delays for review in the summary. `pending_s` gives the time since the last advance for cars still driving when the test stopped. This includes any partial second after the last sample. A long delay can be caused by a collision, reversing, a missed gate or a recovery attempt. A single observation cannot establish permanent deadlock.

`ticks` includes the countdown. `simulation_wall_s` measures elapsed wall time inside the driving loop, including pilot and diagnostic sampling. `worker_s` also includes preparation when needed and restart checks. Concurrent workers share the machine. These timings cannot predict game frame rates.

## Reproduction

Set `NFS_MW_ROOT` to the installed game directory. Run the following in PowerShell from the workspace root with Node.js available for the CSV conversion.

```powershell
$env:M9_MATRIX = Join-Path (Get-Location) 'target/m9-rerun.jsonl'
$env:M9_WORKERS = '7'
$env:M9_IDS = ''
cargo test --offline --locked -p rockport-runtime --lib drive::race_matrix::installed_matrix -- --ignored --exact
node tools/race-matrix.mjs target/m9-rerun.jsonl target/m9-rerun.csv
```

The test rewrites the selected JSON Lines file. It attempts all selected starts before failing on any non-result, preserving the observations for analysis. Run the report command even if the test fails. Omit the CSV path to inspect a partial run. For focused reproduction set `M9_IDS` to comma-separated exact package IDs, for example `race_bin_15/15_2_1_sprint,race_bin_09/9_7_1_drag`. The order of difficulty attempts is unchanged by filtering. Use fewer workers on memory-constrained systems. The default is two.
