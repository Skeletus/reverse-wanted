# M8 pursuit junction and recovery validation

## Evidence

The workspace copy of speed.exe and the installed executable both hashed to
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769CFFDE1D253C` (SHA-256).
REA using Ghidra resolved all four functions in batch
`ev_d6656f20dc5731a4093bd529321bf3e4eddd4a6e74ad56a3d3abff9465b67853`.
The local bundle is `target/m8-recheck-rea.json`.

* 0x442420 performs a search through 0x441c80 and advances retained navigators
  through 0x77bba0. The pursuit command in 0x420400 reads delayed speed through
  0x41d130, advances in 5 m steps and checks lateral projection through 0x7749a0.
* 0x427040 updates speed history, calls 0x420400, applies the speed request
  helper and processes avoidance. The final turn limit uses the corrected
  magnitude in the denominator and an 11.111112 m/s floor. The floor is still
  active. The saved 45-second REA capture reproduced 860 synchronized requests
  and aims in Rust within 0.001 m/s and 0.002 m using captured clipped commands,
  avoidance and velocity. This includes 21 cases at the floor. The selector
  test separately checked 1,104 selections using captured predicates.
* 0x42a0b0 was also decompiled for the reverse pedal review. The installed
  sector 141 barrier runs measured first-half-second reverse acceleration of
  4.40, 2.92 and 5.04 m/s² for COPMIDSIZE, COPGTO and COPSUV. They reached
  6.55, 6.56 and 6.87 m/s in reverse and turned 30° within 1.45 seconds of
  selection. These are Rust measurements. Original synchronized gear and
  wheel-load data are still missing.

## Controller changes and comparison

At 321634 ms the planned exit's lateral normal crossed both cars' trajectories.
The projected command failed, yet its road-edge term still applied about
27.78 m/s against the through path. The controller now rejects that term when
both vehicles cross the edge in the same direction at a substantial angle
and the cruiser is at highway speed. Physical wall and vehicle responses
remain active. The route can still report Rejoining road when outside its
profile, independently of the selected close action.

At 327638 ms the command was already almost perpendicular to the cruiser
before avoidance. The controller now tracks a short-lived intercept direction
across abrupt high-speed changes. It bounds the rate using vehicle grip and
time, holds speed during the correction, and releases on deceleration,
alignment or expiry. This is a Rockport approximation. The first experiment
limited ordinary turns too, missed the integrated speed tolerance and raised
the exit error to 80°. It was discarded.

The [paired comparison](../../analysis/rockport-engine/police-pursuit/m8-junction-comparison.csv)
uses the same 75 poses before and after this change. Each replay uses COPMIDSIZE
and a follow order. The original CSV pairs a held command with a later pose.
Unknown trims, slots, other cars, collision residency and navigator state
limit what this comparison establishes.

| Absolute error | Mean before | Mean after | Maximum before | Maximum after |
| --- | ---: | ---: | ---: | ---: |
| Aim, degrees | 8.876 | 5.578 | 110.380 | 39.338 |
| Requested speed, m/s | 3.573 | 2.450 | 39.278 | 18.266 |

Four poses changed. At 327638 ms, aim error fell from 65.470° to 8.406°.
Rust requested 30.041 m/s against 31.026 m/s, a 3.17% shortfall. At 328024 ms
the aim error remained 4.726°. The largest residual aim error is at 336748 ms
and the largest speed error is at 310030 ms. The 2.93 s integrated run ended
1.67 m away with a 4.05 m/s speed error.

The controller also stops road actions from displacing the airborne action
mid-flight. In the barrier test, some cruisers subsequently fell through
missing collision support. A police-only fallback now checks recent poses
for wheel support, static overlap and nearby vehicles before resetting a
falling cruiser. This can visibly reposition it. It does not repair the
underlying map or protect the player. The barrier test now checks height
throughout all 30 seconds. When all recorded poses are unusable, a
reinforcement can return to the reserve queue. The lead unit has no such
reserve slot.

## Extended pursuit checks

The installed fleet fixture follows two autonomous civilians for 120 simulated
seconds each. The controller and the vehicles run at the normal fixed step.
The player is parked. Visibility continues to use the camera, and the loading
plan now also ranks the current and predicted road sectors of the designated
civilian target after player support. The industrial fixture checks that a
remote city target retains its road owner without losing local sector 221
or exceeding the sector cap.

A prior run lost the GTO after 102 seconds and a separate repeat lost the
target after a crash near the city turn. The Testing Grounds target now
checks for a fall at least 8 m below its route with no ground below it.
It can resume from a supported route point clear of nearby vehicles.
This is a simulation fallback. It can visibly relocate the target and is
specific to the opted-in pursuit scenario.

The timed tests count time within 30 m separately for moving targets.
Stationary containment inflates the all-time number. Streaming and contacts
can change the result between runs. The older BMW corridor fixture also
counts vertical displacement as distance, so its city distance cannot be
used as evidence of route completion.

Four runs per route on the final build all reached four active cruisers.
Heat below is the starting level. Each run lasted 120 simulated seconds.

| Route | Heat | Target above 5 m/s | Within 30 m while moving | Within 30 m overall | Largest nearest-car gap |
| --- | ---: | ---: | ---: | ---: | ---: |
| 10068 → 6361, taxi | 3 | 12.24–12.94 s | 9.85–10.55 s | 117.61 s | 35.1 m |
| 3872 → 3008, sedan | 2 | 45.19–63.58 s | 27.04–43.41 s | 75.48–81.77 s | 142.2 m |

Across all active vehicles, time reported as rejoining ranged from
0.05 to 4.88 car-seconds on the taxi route and 5.77 to 10.12 car-seconds
on the city route. The 14,400 simulation steps per run took 2.11–5.92 s
in total, excluding visual updates and stream polling. These timings
include the rest of the simulation and are not an isolated AI benchmark.
The local logs are `target/m8-done-fleet.log` and
`target/m8-done-repeat-{1,2,3}.log`.

The current director still exposes provisional Heat 1–3. The tests do not
establish native escalation timing, higher Heat levels, original formation
slot choice, or game-wide parity. The comparisons used retained original
captures and automated Rockport runs. A fresh synchronized player-driven
comparison remains outstanding.

## Reproduction

Set NFS_MW_ROOT to the installed directory. The two capture-based tests need
the retained local file `target/police-followup/m8-architecture-evidence.json`.

```powershell
$env:NFSMW_GAME_ROOT = $env:NFS_MW_ROOT
cargo test -p rockport-runtime --lib -- --include-ignored --nocapture --test-threads=2
cargo test -p rockport-runtime --test police_driving -- --ignored --nocapture --test-threads=2
cargo test -p rockport-runtime --test traffic_grounds -- --include-ignored
cargo test -p rockport-world --lib -- --include-ignored
cargo test -p nfsmw-vehicle --lib
cargo build --offline -p nfsmw-drive -p rockport-editor
```
