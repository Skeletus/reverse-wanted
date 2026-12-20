# M8 pursuit fidelity pass

This continues [junction validation](M8-JUNCTION-VALIDATION.md). The baseline is
the prior revision's after column. The original executable SHA-256 is
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.

## Original evidence and limits

REA's Ghidra batch `ev_cb1f706c110aff4b6a2938a3265bb2c1332b6ddacb9a5ad877906b4ac0015893`
resolved 0x440330, 0x4141d0 and 0x4115c0. The two uncertain procedure
matches for the Heat functions were discarded. Local evidence is in
`target/m8f-evidence.json`. A separate Ghidra headless import with
`tools/M5Focused.java` explicitly seeded 00443ba0, 00403240, 00442d00,
004141d0, 004115c0, 00420400 and 00442420. See the local disassembly and
decompilations under `target/m8f-ghidra/seeds`.

At 0x443d55 the Heat update loads the float at row +0x78. The path through
0x404ac0 selects index 14 or the profile byte at +0xb0 capped at 14.
0x403240 reads field 0x80deb840. The update divides elapsed time by the
product of the row float and the selected factor, adds to the previous
value, clamps and calls the setter at 0x443de7. The installed attribute
class 0x551e22b3 has a 15-float array in each of heat_01 through heat_05.
The first entry gives 120 seconds per level through Heat 4. Index 14
gives 600 seconds. Testing Grounds defaults to 14 without a career save.
The editor exposes the index and the scenario key is `heat_factor_index`.
The accumulator uses f64 and advances during host-defined engagement.
The cap is 5. Fleet limits of 1/3/8/8/8, five-second reinforcement delay,
tactic gates, dispatch and reserve order remain host choices. Special
events, career limits and live progression have not been verified.

Computer Use denied the original game launch. There was no running game
available for a new REA capture. The original observations below are
retained data. The next comparison needs a live pursuit with the recorder
in `analysis/rockport-engine/police-pursuit/offroad-probe.js`, matching
vehicle, Think time, target, pre-avoidance vector, corrected vector and
submitted command. The 75 historical poses pair a pose with a held command.
They cannot establish same-frame aim equivalence.

## Steering and collision findings

When a target backs away behind a nearly stopped cruiser, the previous
steering calculation folded a near-180-degree error toward zero. The
controller holds the selected lock through the rear hemisphere with a
grip and wheelbase speed limit. It releases on contact orders, leaving
close pursuit, passing the target bearing or exceeding the speed gate.
This is a host recovery rule. Broadening it to all rearward targets
increased the taxi peak gap to 69.6 m in an intermediate trial.

When the leading car's road projection fails through a bend, its target
navigator can retain the approach tangent. For a fast following target
aligned with the cruiser and no assigned tactical point, the fallback
uses measured travel direction. See the [75 pose comparison](../../analysis/rockport-engine/police-pursuit/m8-fidelity-comparison.csv).
The 336614 and 336748 ms errors fell from 32.405° and 39.338° to 4.677°
and 7.247°. Errors increased by 1.146° at 311097 and 0.414° at 312564.
The outstanding 312581 ms pose has a 12.50 m route offset inside the road
edges, a 31.116° error and a 37.913 m/s request against 26.245 m/s.
The held command and missing simultaneous fleet observations limit attribution.

The streaming planner considers the designated civilian and up to eight
cruisers outside the player's immediate area. It requests adjacent road
owners and forecasts two seconds ahead. Resident ground can retain an
owner missing from the visibility selection. The player keeps priority
under the existing 42-sector and 384 MiB limits.

The installed collision scan samples the line from (4801.55, 13.70,
−1062.09) to (4798.28, 13.70, −1042.78) at 21 points. Sector 1675 supports
the first five and 1665 supports the remaining sixteen. This is a real
package boundary with continuous support when both are present. The test
requires both in the forecast plan. A separate isolated fixture starts
on 141. No package within the 30 m bounds search supplied ground near
(397.64, 166.10, −2467.16) within the tested vertical window. That
fixture cannot establish whether live streaming alone prevents falls.
The emergency recovery remains available. A plan assertion alone does
not establish timely publication or absence of visible repositioning.

The police controller checks for missing ground at braking distance and
four metres beyond. It applies the brake if both probes miss and feeds
a prolonged stop into existing stuck recovery. A missing rear landing
ends a reverse manoeuvre through the ordinary transmission path. These
are host interlocks. They do not change the BMW solver or create ground.
The debug log prints each emergency reset. The isolated barrier sequence
went from 13 police resets in `target/m8f-third-unit.log` to one with
forward checks and zero with both checks in `target/m8f-pass-unit.log`.
The remaining civilian reset in that log is deliberately induced by
`installed_pursuit_target_recovers_only_below_support`.

The pose replay now loads the measured corridor through the publication
barrier. Midpoint-only loading left several unit 2 samples without ground.
At 327638 ms the request is still 30.041 against 31.026 m/s with 8.406°
error and normal pursuit. At 336748 ms, the final pose of unit 3, the
forward probes still miss. The navigator requests 16.506 m/s but the
interlock brakes. Its 7.247° aim error therefore describes only the
command. Across the 75 rows mean absolute speed request error fell from
2.450 to 2.392 m/s and mean bearing error from 5.578° to 4.801°.

## Fleet runs

The [run table](../../analysis/rockport-engine/police-pursuit/m8-fidelity-runs.csv)
uses the maximum of the per-tick nearest active cruiser distance. Each
run is 120 simulated seconds with full vehicle steps, contacts, stream
polling, reinforcements and autonomous civilian controls. Destinations
are fixed. These are headless simulated pursuits. Original player-driven
and open-ended unscripted testing are outstanding. The target sometimes
stops for most of a run. Read time within 30 m alongside the columns
restricted to forward speed above 5 m/s. Timing measures the full step
on a shared machine, excluding visual updates and streaming polls.

The two intermediate runs labelled `final-fleet` and `repeat-final`
preceded the passing change. One Heat 2 replay reached 169.6 m. At tick
13200 the sedan was travelling at 15.6 m/s, COPSUV requested 13.9 m/s
and COPMIDSIZE was yielding behind it. The installed table confirms
COPSUV has a 13.889 m/s ceiling and gains [0.5, 1.0]. The limit is
preserved. A faster distant trailing cruiser can choose an authored
adjacent lane when the slower vehicle is in its path. The clearance
check considers projected traffic over 1.5 seconds, surface support,
curvature and obstruction. The normal bumper constraint remains active.
This is a host tactic. A unit test covers empty lanes, an approaching
vehicle from behind, and a leader already faster than the target.

### Adverse runs and refinements

The `pass` runs included the adjacent lane change. In `pass3` Heat 2,
the three units were within 18 m at tick 9600. At tick 10800 the two
stationary yielding cars and a recovering car were all over 140 m away.
The maximum nearest gap reached 523.2 m. Yielding without contact could
prevent the stuck timer from starting. The next revision also counted
a distant queue below 1 m/s as blocked if the target exceeded 5 m/s
and was over 30 m away. The normal progress test still applies.

The `queue` trials also tested a 36 m braking preview cap. It introduced
extra brake overrides in the recorded turns and was reverted to 22 m.
In `queue2` the civilian fell at 27.75 s before the sector 1665 load
appeared in the trace. In `queue3`, a cruiser far behind on a separate
road fell below the map at tick 11906. That test failed. There is no
completed Heat 2 summary for it in the CSV. The `priority` revision
keeps the queue fix and ranks nearby road owners by distance from the
pursuit vehicles. It searches a three-second radius clamped to 45–120 m
in addition to the two-second directional forecast. This allows roads
around turns to enter the decode queue before a vehicle faces them.
The planner still depends on asynchronous asset decoding and publication.
The recorded trajectories change with delivery timing. None of these
runs proves a worst-case bound or resolves the entire city gap problem.

In the `priority2` Heat 5 trial the taxi reversed downhill at up to
11.6 m/s in the sampled trace. The midsize remained stationary in Yielding
and the nearest gap reached 303.2 m. The positive target speed threshold
was preventing recovery. The `release` revision removes that threshold.
A distant stationary queue can now enter recovery regardless of the
target's gear. In the same trial a GTO briefly resumed throttle near an
unsupported edge as its braking distance contracted and fell at 20.17 s.
Requiring both probes to regain ground on every approach caused 1.033 s
of renewed low-speed GTO contact in the sector 141 test, above its 0.25 s
limit. The final `ship` revision applies that release condition only beyond
30 m. The recovery suite passed for all three models, including the same
initial reverse acceleration, peak speed and turn times as before. A
repeat still reset the GTO at 20.17 s. Visible repositioning remains open.

## Final validation

Three runs of four two-minute scenarios produced 24 simulated minutes.
The fleet comprised COPMIDSIZE, COPGTO, COPSUV and COPSPORT, with
three or four active at peak. The table gives maximum nearest gaps in
metres, in the order ship-fleet, ship2 and ship3.

| Corridor | Heat | Density | First | Second | Third |
| --- | ---: | ---: | ---: | ---: | ---: |
| 3872 to 3008, sedan | 2 | 0 | 70.2 | 98.3 | 178.7 |
| 10068 to 6361, taxi | 3 | 0 | 35.1 | 35.1 | 35.1 |
| 3872 to 3008, sedan | 4 | 0.40 | 68.0 | 32.7 | 43.7 |
| 10068 to 6361, taxi | 5 | 0.85 | 34.4 | 176.5 | 34.4 |

The Heat 2 worst case exceeded the earlier 142.2 m. The sedan drove
forward above 5 m/s for 82.33 s on that run, with a cruiser within
30 m for 44.96 s of that time. The original baseline run had 42.41 s
and 23.87 s respectively. These trajectories differ too much to claim
a reliable improvement. Five support resets appeared across the three
final logs. High Heat coordination, pursuit gaps, collision availability,
brake overrides and live comparison remain open.

The runtime library passed 183 tests, police integration 7, world 24,
installed driving tables 1, civilian integration 14 and vehicle library
174 with two ignored. The editor and drive binaries built offline.
The editor emitted ten warnings. The tests include shorter Heat 1–5
coordination and traffic scenarios. Their assertions are functional
checks and do not enforce original-game fidelity.

## Reproduction

Set NFS_MW_ROOT to the installation directory. The retained synchronized
checks require `target/police-followup/m8-architecture-evidence.json`.
The trace rows contain lane, tick, unit, target position and signed speed,
cruiser position, actual and requested speed, gap, mode, lane, goal and
assignment. They are sampled every 60 physics ticks. Summary metrics use
every tick. Use a serial repeat to separate concurrent scenario output.

```powershell
$env:NFSMW_GAME_ROOT = $env:NFS_MW_ROOT
$env:M8_TRACE = 1
cargo test -p rockport-runtime --lib -- --include-ignored --test-threads=2 --nocapture *> target/m8f-ship-unit.log
cargo test -p rockport-runtime --test police_driving -- --ignored --test-threads=2 --nocapture *> target/m8f-ship-fleet.log
cargo test -p rockport-runtime --test police_driving installed_sustained -- --ignored --test-threads=1 --nocapture *> target/m8f-ship2.log
cargo test -p rockport-world --lib -- --include-ignored --nocapture
cargo test -p rockport-assets --lib installed_pursuit_driving_tables -- --include-ignored --nocapture
cargo test -p rockport-runtime --test traffic_grounds -- --include-ignored
cargo test -p nfsmw-vehicle --lib
cargo build --offline -p nfsmw-drive -p rockport-editor
```

Repeat the serial command into `target/m8f-ship3.log`. To regenerate
the CSVs, run the following from the workspace root with the retained
logs. The script replaces the two summary files. Omit unavailable
historical logs for a comparison containing just the new trials.

```powershell
node analysis/rockport-engine/police-pursuit/summarize-m8.mjs target/m8f-ship-unit.log target/m8f-before.log target/m8f-final-fleet.log target/m8f-repeat-final.log target/m8f-pass-fleet.log target/m8f-pass2.log target/m8f-pass3.log target/m8f-queue-fleet.log target/m8f-queue2.log target/m8f-queue3.log target/m8f-priority-fleet.log target/m8f-priority2.log target/m8f-priority3.log target/m8f-release2.log target/m8f-ship-fleet.log target/m8f-ship2.log target/m8f-ship3.log
```
