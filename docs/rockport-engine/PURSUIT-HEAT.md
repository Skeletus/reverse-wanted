# Rockport pursuit Heat and police tactics

Run **Run Rockport Free Roam.cmd** with `NFS_MW_ROOT` pointing to the original PC installation.
With ambient police enabled, the [Heat meter](HEAT-HUD.md) starts at ×1 for a new car.
Patrols engage on contact, witnessed speeding and observed collisions with traffic or props.
Cooldown pauses escalation. Escape, arrest and wreck return units to the pool.
See [pursuit extensions](PURSUIT-EXTENSIONS.md) for career saves, the scanner,
map markers and special deployments.

## Profile selection

The installed VPAK class `0x551e22b3` contains these seven rows. The runtime
reads them from `GLOBAL/ATTRIBUTES.BIN` once at setup. The last columns give the
observed base cooldown divisor, wave budget and backup countdown.

| Heat | Ground vehicle | Ground slots | Speed lag, s | Cooldown, s | Wave | Backup, s |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 1 | COPMIDSIZE | 4 | 1.75 | 20 | 5 | 180 |
| 2 | COPGHOST | 5 | 1.5 | 45 | 10 | 120 |
| 3 | COPGTO | 7 | 0.75 | 75 | 15 | 120 |
| 4 | COPGTOGHOST | 8 | 0.5 | 90 | 20 | 120 |
| 5 | COPSPORTHENCH | 10 | 0.1 | 120 | 25 | 90 |
| 6 | COPSPORTGHOST | 8 | 0.1 | 120 | 30 | 90 |
| 7 | COPSUVPATROL | 6 | 0.5 | 120 | 15 | 90 |

The number of ground slots is interpreted from the first Cops entry's field at +16.
The second slot at Heat 4–6 names COPHELI and enables a separate aircraft.
Heat 6 also includes two patrol SUVs. Heat 7 has no aircraft.
The vehicle key at +8 selects an installed police model. The host keeps existing cars
during a promotion, refills the wave and admits new models as slots open. A destroyed
unit consumes the wave budget. Streaming retirement alone does not. The host uses
five seconds between new placements and retries after one second if none is suitable.
The native backup countdown is separate from that placement delay.

The executable selects an index from a profile byte at +0xb0, capped at 14, or
forces 14 on the branch through `0x404ac0` with an event type of 8. Rockport
free roam chooses index 0. This yields a nominal 120 seconds per tier through
Heat 4, then 600 seconds each for Heat 5 and 6. Allowing continuous escalation
to 7 is a host choice. Testing Grounds keeps its configurable index, default 14,
which yields 600 seconds per tier. Its manually selected fleet, placement order,
admission limits, continuous civilian tracking and explicit tactic overrides are
preserved. Use a player target, Auto and initial Heat to exercise the shared plan.
A civilian-target test never shows that civilian's Heat on the player's HUD.

## Player pursuit and support

The VLT profiles supply the following percentages. The game rolls for spikes
only when a block is requested. A qualifying request can wait for a clear site.

| Heat | Roadblock per opportunity | Spikes on a block | Air support |
| --- | ---: | ---: | --- |
| 1 | 0% | 0% | No |
| 2 | 10% | 0% | No |
| 3 | 25% | 0% | No |
| 4 | 30% | 70% | Yes |
| 5 | 40% | 80% | Yes |
| 6 | 50% | 85% | Yes |
| 7 | 35% | 85% | No |

Ground sightings refresh every 250 ms and aircraft sightings every 125 ms.
The director holds the last report between observations. A ground observer with
sight must be close enough to complete a player bust. Air sight can keep the
chase alive. Without either, the closest car checks a bounded extrapolation of
the last known pose and other cars can sweep the forecast exits. This preserves
the existing cooldown clock.

The predictor traces connected directed lanes up to 550 m. It ranks turns
using vehicle motion, road continuity, deceleration and the previous prediction.
The command layer keeps a ground observer, bids available cars by estimated
arrival time and preserves a meeting point while the predicted exit stays valid.
It can put a second car on a distinct branch. A hard turn, reversal or braking
releases those assignments. Remaining units use the installed formation rules,
with speed limits for following distance and at most one contact assignment.
An officer moving to a forward slot limits closing speed while directly behind
the target. The limit lifts once there is lateral room to pass or an explicit
contact order. The same approach limit protects moving civilian test targets.
The Testing Grounds fleet panel shows the shared plan and support status.

An aircraft uses the installed COPHELI body, separate main and tail rotors and
loop 25 of FX_Helicopter_MB.abk. It flies ahead, searches around the last fix
after losing sight, leaves after 90 s and has a 7 s departure and 28 s relief
interval. The audio mix includes stereo placement and Doppler.

The director waits for a second above 14 m/s before setting up a block. It
checks visibility from the camera, ground support, road width, curvature,
traffic and predicted arrival time. Up to four reserve vehicles hold with
their brakes applied, leaving a gap and preserving any queued reinforcement.
The [special deployment rules](PURSUIT-DEPLOYMENTS.md) describe the limits
by Heat, how an incoming SUV wave affects timing, and how a clean pass counts.
Those temporary units count separately from the chase admission limit.
They release on contact, a sustained route change, a pass or a timeout and
return to reserve when clear and hidden. A strip checks each grounded wheel's
swept path. Punctures affect only the player's native vehicle and last until
vehicle reset. Each flat retains 22% longitudinal and 18% lateral tire grip.

These prediction, placement, flight, audio and tire rules are Rust gameplay
tuning. The executable identifies a separate helicopter pursuit goal at
`0x42ab80` and sight handling at `0x443ba0`. The installed profiles and
models establish eligibility and presentation. The strip is a procedural mesh.

## Executable observations

The tested x86 speed.exe SHA-256 is
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
The attributes file SHA-256 is
`3d0362f2c052b2f93576852f504cb7806b14eefbf83b8531d45dc1d430ec6337`.

- **Clock.** `0x442ed3` and `0x442efb` register 0.25 and 1.0 increments.
  `0x6ecd90` accumulates those increments to 1. Rust assumes 60 passes per
  second from the [earlier capture](POLICE-AI-NATIVE.md), or 15 main updates
  per second. `0x443cb5` skips Heat in state 2. `0x443d55..0x443de7` adds
  elapsed divided by the product of layout +0x78 and the selected factor
  (key `0x80deb840`), stores a float, and clamps to the constructor bounds.
  The index-0 Rust test changes tier on updates 1801, 3601, 5401 and 7201.
  These are simulated transitions with rounding at each store.
- **Sight.** The cop table `0x8923e8` at +0x758 has getters and callbacks
  at slots +0x74, +0x7c and +0x88. `0x42ac90` checks sight every 0.25 s.
  `0x416540` checks distance against +0xb0 and +0xb8, facing against
  −0.3 on the outer band, and geometry at half a metre above both positions.
  Both distances are 151 m in the five standard rows. Other collections
  have a smaller inner radius. `0x44423a` uses +0x98 for nearby unit counts.
  The Rust visibility query uses the streaming collision world and holds
  each observation between checks.
- **Loss and capture.** The unseen timer starts at −5. `0x444174` takes its
  minimum with individual unit timers. Above 7 s the update can enter state 2,
  then normalizes by +0x90 and ends in state 4. Reacquisition multiplies
  progress by 0.93 with a 0.05 floor and a 2.5 s state-change gate.
  The ordinary slow-target path uses speed key `0x769e8d9e`, a 15 m
  distance check, +0.25 or −0.5 times main elapsed, and the full-rate
  callback's accumulator. Above 5 it enters state 3. The host uses nearest
  eligible ground car distance and a stationary last-known position in cooldown.
- **Backup.** `0x40a9b0` loads +0x70 and +0x9c and clears a spent counter.
  `0x44428e..0x4442f7` reconciles the remaining count with nearby units
  and starts the +0xa0 timer at the threshold. `0x444542..0x444574`
  decrements the active countdown and calls the initializer on expiry.
- **Tactics.** `0x443f30..0x4440d9` gates strategy changes, alternates
  strategy 7 with weighted selections from key `0x5c2a7972`, and adds a
  random term below three seconds. The default delay uses `0x7648c884`.
  Rust assumes the 15 s gate begins with pursuit activation. It uses the
  extracted `0x627320` middle-bit generator with a local seed of 1.
  `0x440330` dispatches seven strategies. `0x4410a0` and `0x40abb0`
  form circles for slow targets. `0x41cf40` and `0x41d130` interpolate
  speed on a 16-sample ring at 0.125 s spacing. Rust seeds the ring at
  the first observed speed and uses the current tier's lag.

## Evidence and limits

REA used Ghidra 12.2. The local bundle is in `target/heat-study/rea-heat.json`.
REA did not resolve some entries, including `0x443ba0`, `0x443300` and
`0x4407e0`. Explicit Ghidra seeds supplied their listings. Local outputs
are under `target/heat-study/seeds`, `target/heat-study/sight`,
`target/formation-ghidra/seeds` and `target/heat-hud/seeds`.
The [seed procedure](POLICE-AI-NATIVE.md#reproduce) accepts the addresses above.

- Pursuit constructor and dispatcher `ev_5a95d7a782a5ac86a4c836f22c8741bace4798574d8cc1324875b26b7938b8d9`
- Heat accessors, backup initialization, reaction history `ev_78e385146d49fca94ee12c3241eba0b5adfded4dff2e7219cdc1a8f4201bcb73`
- Scheduler and random stream `ev_5aa64383c8e04f306a8bf200878b620671fcda578e45a0d21791cf71360f8960`
- Event predicate and scheduler registration `ev_c1d1e01d59c0be22477594351f0dad428ce547f2eb49e1775b12e12aa81aa9ba`
- HUD, circular formation and strategy scaling `ev_4222790ea66a8913e74e450b5dbb5dbc0237cd99f9aa2101919b6871e4463512`
- Police sight and pursuit interfaces `ev_e323468f14138101292eca2a1b47ea2be20c324af4641616692bd9c636a8d804`

Exact parity remains unverified. The original telemetry covers driving inputs and
poses, without synchronized Heat and dispatch state. The game-wide random stream,
original career and special event branches, exact shelter predicates,
the native support controllers, audio event layers, special unit predicates, secondary steering
vectors, and the native manager's placement policy remain outside this pass.
The formation adapter uses the Rust lane network, obstacle filtering, vehicle physics
and recovery. The [earlier notes](M8.4-HEAT-AND-PURSUIT-EVIDENCE.md) describe
a previous Testing Grounds implementation.

## Reproduce the checks

```powershell
cargo check --offline --workspace
cargo test --offline -p nfsmw-render -p rockport-assets -p rockport-runtime --lib
cargo test --offline -p rockport-assets --lib installed_pursuit_profiles -- --ignored
cargo test --offline -p rockport-runtime --lib -- --ignored installed_heat_clock installed_ambient_police installed_director_stages original_hud_resources
cargo test --offline -p rockport-runtime --test police_driving -- --ignored --nocapture --test-threads=2
cargo test --offline -p rockport-runtime --lib -- --include-ignored police_prediction police_coordination::command police_air police_block traffic_audio
cargo run --offline -p rockport-runtime --example pursuit_support -- --capture
```

The support example drives a player-target Heat 5 run starting on lane 10068.
It checks ground and air indicators against the live dispatch state and
requires a staffed block with a strip and an independent aircraft sighting.
The capture mode saves nine checkpoints in `target/pursuit-support`.
The scripted driver increases throttle on the approach to the tunnel exit.
Running without `--capture` exercises reset and hidden support slots.

The installed ambient fixture starts pursuits both ways, measures a getaway,
then freezes poses and forces promotions to check each reserve, the HUD and
render transforms. A separate loss sequence checks cooldown and escape.
The sustained civilian fixtures wait for initial sector residency before timing
the moving pursuit and close containment after an early stop. These tests run
the Rust simulation.

