# M9.3 and M9.10 · Rival driving

## What the original files establish

The inspected x86 executable has SHA-256
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
All addresses below are virtual addresses in that image. The evidence combines
static Ghidra disassembly with direct PE reads and installed VPAK records. This
pass did not record live original opponents.

| Input | Evidence and scope |
| --- | --- |
| Vehicle roster | The 39 stock road and competition car entries in `rockport_assets::vehicles::RACERS` have matching `pvehicle` (`0x4a97ec8f`) and `ecar` (`0xa5b543b7`) records. The loader checks the relocated model string at `pvehicle+0x1c`, follows inherited attributes, uses entry zero of each upgrade array and resolves the collision model from `GLOBALB.BUN`. |
| Physical capability | `0x43a9a0` builds the AI acceleration table. `0x413ee0` selects the lesser of tire values at offsets `+0x38` and `+0x3c`, reads the rigid-body value at `+0xf0` and combines the load returned by `0x66bae0` with mass to derive the second cornering coefficient. The existing `road_corner_speed` evaluates the positive root used by `0x407940`. |
| Road and steering | `0x42ef90` initializes the road action. `0x778910` examines a route buffer and a direction correction. The existing `Steering` follows the `0x42a390` feedback path. The suspension lock comes from `0x69ea0c` and `0x6a9700`. See [M8.2 steering evidence](M8.2-POLICE-DRIVING.md). |
| Difficulty | For non-player context 0, `0x408e30` reads CatchUp through `0x5fc7a0` and uses DifficultyLevel through `0x5fac10`. Enabled difficulty values at `0x890724` are 0.15, 0.40, 1.00. Disabled values at `0x890730` are 0.15, 0.40, 0.80. Context 2 separately normalizes SkillLevel from `0x404990` by 0.01, clamps to the unit interval and applies another adjustment. |
| Catch-up | `0x5ff990` skips context 0 correction when CatchUp is off. Its default distance and gain curves have five samples over 0 to 100 at intervals of 25. The difficulty selector at `0x8a37d8` is 0, 0.5, 1. Context 2 has a different modifier and a boss branch that moves the selector halfway toward 1. |

The default curve descriptors at `0x8f5b58`, `0x8f5b6c`, `0x8f5b80`
and `0x8f5b94` reference these values, respectively.

| Progress | 0% | 25% | 50% | 75% | 100% |
| --- | ---: | ---: | ---: | ---: | ---: |
| Distance A, `0x8a3774` | 1000 | 900 | 750 | 600 | 800 |
| Distance B, `0x8a3788` | 300 | 275 | 250 | 150 | 250 |
| Gain A, `0x8a379c` | 0.75 | 0.75 | 0.75 | 0.50 | 0.25 |
| Gain B, `0x8a37b0` | 0.75 | 0.75 | 0.75 | 0.75 | 0.25 |

## Rust decisions

The existing installed vehicle builder now supports stock racers. It reads each
car's torque, ratios, wheelbase, axle forces, suspension, mass, inertia,
collision shapes, steering scale and aero. Stock engine data provides the
induction, crank, differential, drag, tire mix and yaw inputs that otherwise
depend on the player or pursuit configuration. The CTS and Elise require nine
child collision primitives. The shared model loader selects undamaged KIT00
body parts and places the four wheels at their ecar pivots. Body colors use a
fixed palette for the runtime skin material. Custom upgrades, paint decals,
driver meshes and separate brake hardware are outside this assembly.

The controller reads vehicle state and produces ordinary throttle, brake and
steering inputs. `Vehicle::step` runs the force solver and automatic gearbox at
120 Hz. Drivers never write a pose, speed, wheel load or tire coefficient. No
extra pursuit thrust is applied. Drag competitors hold a lane and can change
it to pass or avoid a hazard. They use the automatic gearbox.

The chosen difficulty contributes 70% of the baseline decision parameter and
the stock opponent skill contributes 30%. With catch-up enabled, the driver
samples the two distance curves and two gain curves at its own race progress,
interpolates each pair using the difficulty selector and uses the boss adjustment
for boss races. It adds `clamp(2 * gap / max(distance, 100), -1, 1) * gain`
to the baseline, then clamps to [0, 1]. The gap is the player's signed lead in
metres along the course. The exact original units and two additional terms
involving 0.00005 and 0.01 remain unresolved. The observed CatchUpOverride
gate is off in this catalog, so CatchUpSkill does not replace the default
curve. The original career context also uses the signed profile modifier
from `0x5dc1a0` in both skill and pressure calculations. Its result-dependent
adjustments and persistence are outside the current session. See
[M9 data evidence](M9-DATA.md) for the profile calculation.

The resulting parameter changes launch reaction, pedal application, braking
margin, planning frequency and how much available cornering capability the
driver aims to use. Planning samples upcoming bends and crests, then computes
an entry speed allowing room to brake. Three deterministic styles vary
turn-in, passing clearance and willingness to cover the inside when another
car is closing. These are independent racing choices. The controller checks
predicted traffic clearance, cars already alongside and three forward rays
at body width along candidate lines. When all nominal lines hit a wall, it
can test adjacent road support before attempting to clear a median. At steep
drops the controller checks the wall at takeoff height to distinguish a clear
lip from a barrier. In a low-speed pass, steering blends in the bicycle
model's requested wheel angle for the installed wheelbase. A stalled driver
checks behind before reversing and steering back toward the route. A car
stranded upside down, off the loaded road or behind an impassable wall may
remain stuck.

## Reproduction

Set `NFS_MW_ROOT` to the supplied installation, then run the following tests.

```powershell
cargo test --offline -p rockport-assets --lib installed_racer_catalog -- --ignored
cargo test --offline -p rockport-runtime --lib racing::driver:: -- --include-ignored --nocapture
```

The installed course test accepts `RACE_EVENT` (qualified event ID), `RACE_CAR`
(installed car name), `RACE_DIFFICULTY` (Easy, Normal or Hard) and `RACE_TRACE` (set
for half-second telemetry). Setting `RACE_PROBE` to a distance in metres also
prints surface heights relative to the route across the road at 4 m intervals
and local collision triangles. With tracing enabled, the 24 m around the
probe also report wheel speeds and normal loads every eighth of a second.
It loads the selected route's collision strips, walls and event barriers,
starts one stock rival on the first rival grid slot and requires
ordered, swept gate crossings for one traversal. It isolates the driver from
streaming timing, dynamic props, other racers and pursuit pressure. These
measurements do not establish full-field completion or native time parity.

To repeat the traversal sweep, start a clean PowerShell session with
`NFS_MW_ROOT` set. The following selects the runtime test executable from
Cargo's build output and iterates the loaded event IDs.

```powershell
$artifact = cargo test --offline -p rockport-runtime --lib --no-run --message-format=json |
    ForEach-Object { $_ | ConvertFrom-Json } |
    Where-Object { $_.target.name -eq 'rockport_runtime' -and $_.executable }
$test = $artifact.executable
$events = & $test racing::course::installed_routes --include-ignored --nocapture |
    Where-Object { $_ -match '^COURSE ' } | ForEach-Object { $_.Split(' ')[1] }
$env:RACE_CAR = 'CORVETTEC6R'
$env:RACE_DIFFICULTY = 'Normal'
foreach ($event in $events) {
    $env:RACE_EVENT = $event
    & $test racing::driver::tests::installed_course_drive --ignored --nocapture
    if ($LASTEXITCODE) { Write-Warning "Traversal failed at $event" }
}
Remove-Item Env:RACE_EVENT, Env:RACE_CAR, Env:RACE_DIFFICULTY
```

## Local measurements

The installed catalog test resolved 39 vehicle definitions. All 39 launched
in the shared solver. The four cars tested through the full 534.2 m test
course, including a 60 m radius turn, finished in 13.6 s (CORVETTEC6R),
14.3 s (CARRERAGT), 15.4 s (FORDGT) and 15.9 s (GALLARDO). The maximum
distance from the road centre in these four tests was 2.8 m. On artificial
flat pavement, a stock RX8 passed a stationary player from 14 m behind
without overlapping its footprint. A separate CORVETTEC6R completed the
360 m drag pass in 9.3 s.

The installed examples below use one stock CORVETTEC6R on Normal, no lead
or deficit and the first rival grid slot. Even the solo tollbooth course uses
a rival here to exercise the road. A pass requires every timing gate in
order, including the finish. Circuit and knockout measurements cover one lap.

**All 217 distinct event IDs passed the isolated driving test** with the
physical event barriers included. The final CORVETTEC6R Normal rerun after
the route change at road 858 covered 1,945.2 km in 51,369.0 simulated seconds,
summing the printed lengths and times. Some events share road segments.
The sweep checks driving through the checkpoint sequence. It excludes
camera scores, completion rules, time allowances, lap transitions, opponents
and streaming. The separate director and integrated field tests cover some
of those interactions.

Earlier runs exposed cars tipping over steep drops after braking for walls
below the takeoff surface. At 4.5.2 the road graph lay below a raised ramp.
Rechecking rays at the height of the actual rising surface let the driver
carry speed across that gap. At 6.5.2 the previous path ran into a ledge.
A route constrained by the speed cameras resolved that path. The revised
speedtrap drives finished in 207.2 and 253.2 s respectively. Other cars,
styles, grid positions and moving obstacles can still produce different
outcomes.

### Recoveries and route changes

A separate Easy FORDGT test on sprint 10.2.1 originally stalled at 6,671 m.
The upper surface slopes across the road while adjacent collision resources
`0x18` and `0x1b` have horizontal upper edges. The car hit the exposed edge
at about 33 m/s. After the impact both driven wheels had zero measured normal
load. Reversing spun them without moving the car.

The driver now checks low wall hits against the height of the road on both
sides. When a drop has a clear high side, the driver prefers that line
subject to traffic and wall clearance. This is a geometric prediction in the
independent controller. It has no event-specific position or vehicle check.
The first rerun using the high side finished the original 8,922.5 m path
in 275.2 s. The revised race barriers exposed a second rollover further on.
After preferring through roads over two optional jumps, the FORDGT finished
the 8,949.0 m alternative in 263.5 s. The installed regression
`installed_fordgt_easy_sprint` covers the whole course. A synthetic test
retains direct coverage of both directions of banking.

At a diagonal edge the driver can approach from the outside and turn to
cross more squarely. The controller plans to brake to 18 m/s before this
maneuver, then releases the braking constraint near the lip. At a gap in a
raised deck, it estimates a crossing time for one tire radius of free fall.
That time sets a desired entry speed using the observed gap and wheelbase,
with an allowance for climbing the ramp. These are independent driving
heuristics applied to the pedal targets. They cannot accelerate the actual
car beyond the shared solver's capabilities. The raised deck regression
`installed_elevated_ramp_gap` finished 4.5.2 in 224.7 s with the Easy FORDGT.

On 7.2.3, a collision at 8,089 m showed that a corner within the car's
tire limits can still put a long steering preview through a single-lane
wall. For bends with less than 3 m of road on each side of the route,
the driver now estimates how far the straight chord can deviate from the
curve using `abs(curvature) * preview² / 8`. It brakes earlier if the chord
would use the remaining clearance between the car and the road edge. The
regression `installed_narrow_lane_bends` finished the 10,609.3 m road in
296.9 s with the Normal CORVETTEC6R.

If the car slides along a wall while the driver is trying to regain the
course, the controller can reverse to turn the nose away from the wall
before countersteering. Stationary blockages retain the shorter backing
maneuver. Both check for obstructions behind the car.

The 911TURBO on Hard entered a switchback at 4.2.1 and hit the entrance
wall at 7,090 m. Its backing turn then swung it into the opposite wall.
When a new reversal begins within 5 m of the previous reversal and the
road half-width is below 2.5 m, the controller now limits the distance
backed up to that half-width, including estimated braking distance. The
usual limit is 4.5 m. The `installed_narrow_entrance_recovery` regression
finished the 12,812.2 m course in 375.3 s. Rolls onto the roof, a boxed-in
car and deep vehicle overlaps can still defeat input-only recovery.

In the 217-route CORVETTEC6R comparison, all routes passed before and after
this last change. The reported elapsed times and peak position errors
matched on 215 routes. Time increased from 352.7 to 353.7 s on 4.2.1 and
from 232.1 to 232.3 s on 3.2.2. Peak errors on both were unchanged.

#### Narrow entrance comparison

For 4.2.1 the same isolated course test ran on Easy, Normal and Hard for
each stock car below. The test failed when a driver made less than 3 m
of new route progress in 12 s. Each run required a full ordered traversal
of the 12,812.2 m route.

| Car | Completions before | Completions with shorter retries | Recovered runs |
| --- | ---: | ---: | --- |
| 911TURBO | 1/3 | 3/3 | Easy, Hard |
| BMWM3GTRE46 | 3/3 | 3/3 | |
| CORVETTEC6R | 3/3 | 3/3 | |
| CARRERAGT | 2/3 | 3/3 | Easy |
| FORDGT | 3/3 | 3/3 | |
| GALLARDO | 0/3 | 3/3 | Easy, Normal, Hard |
| DB9 | 3/3 | 3/3 | |
| **Total** | **15/21** | **21/21** | |

The six failures occurred between 7,090 and 7,130 m. These runs use the
same isolated grid slot and style as the 217-course test. Encounters with
other cars can produce different outcomes.

#### Full-field retry comparison

The [third catalog field sweep](M9-MATRIX.md) ran before the shorter retry was
added. A [supplemental run](M9-matrix-narrow.csv) repeated all three
difficulty settings for the 22 events where any driver had a sampled delay
of 20 s or more. Here a delay is the longest sampled interval without more
than 10 m of new progress. The field includes ordinary opponents, police
and civilian traffic. The automated player also uses the driver's planning
and recovery controls. These starts overlap the catalog sweep and are
counted separately.

| Same 66 field starts | Before | With shorter retries |
| --- | ---: | ---: |
| Director results | 60 | 60 |
| Player victories | 37 | 37 |
| Starts stopped at the player delay limit | 6 | 6 |
| Rival starts | 120 | 120 |
| Rivals with a delay of at least 20 s | 19 | 20 |
| Rivals still delayed by at least 20 s at stop | 12 | 13 |

All player outcomes matched. Elapsed ticks changed on four starts. Six
starts had changes to rank, finish time, distance or delay in at least one
slot. The supplemental test reported failures for the six non-results.

The trade-off is visible on 4.2.1. On Easy the BMWM3GTRE46 rival's longest
delay rose from 7 to 146 s and it was still at 7,097 m when the player won.
The same stock model finished in both isolated Easy runs in 345.9 s. On
Normal the automated player's delay fell from 8 to 2 s and the rival's
from 10 to 5 s. On Hard the player still exceeded the delay limit at
7,150 m. The DB9's longest delay on 3.2.2 fell from 10 to 9 s at each
difficulty. The shorter retry remains enabled because it let six more
isolated runs clear the entrance. A rival can still get caught there in
traffic.

#### Reverse Circuit 5.1.1

The full field showed repeat delays around (3129, 19, −563). The Normal FORDGT reproduced the issue in an isolated drive. The road at 2,126 m had a narrow elevated surface, followed by a drop of roughly 4 m. The car landed sideways. All four measured wheel loads fell to zero. By 2,174.5 m the body was stationary. Reverse requests changed gear and pedal demand, but wheel speeds remained zero. Changing steering during a retry could not provide traction.

The route search now prefers the adjoining through road when it is legal and close in length. The shortcut remains available. The [installed regression](../../crates/rockport-runtime/src/racing/driver/tests.rs) finished the revised 6,773.1 m lap in 173.7 s, with peak position error 3.8 m. The earlier path was 6,763.9 m. An isolated DB9 on Hard completed 3.1.2 and a FORDGT on Easy completed 3.3.1 reverse despite delays at those locations in the full field.

#### Rejected recovery experiments

I tested an additional strategy for drivers staying within a 9 m radius. It tried backing straight and then changing steering direction, subject to rear clearance. With a 12 s threshold the 22-event sample fell from 60 to 57 results and from 41 to 38 player finishes. The corresponding catalog run recorded 642 results in 651 starts and 23 rival delays of 20 s or more. At 30 s the same 22 events produced 60 results and 41 finishes, with 21 rival delays and 13 still pending. Neither variant reliably reduced stalls. Both were removed before the final route check. Vehicle physics and the test's failure threshold stayed unchanged.

### Timing examples

| Event | Mode | Road length | Elapsed simulation |
| --- | --- | ---: | ---: |
| 15.2.1 | Sprint | 5566.5 m | 146.8 s |
| 15.1.1 | Circuit | 3263.8 m | 91.2 s |
| 14.3.1 | Lap knockout | 3852.0 m | 99.8 s |
| 12.5.1 | Speedtrap | 5771.5 m | 180.2 s |
| 9.7.1 | Drag | 1286.4 m | 29.6 s |
| 2.4.3 | Tollbooth | 17419.8 m | 440.2 s |

With the same car and zero gap on sprint 15.2.1, Easy took 153.6 s and
Hard took 135.3 s. The analogous drag times on 9.7.1 were 30.1 and 28.6 s.
The decision settings do not guarantee faster runs at every difficulty.
On circuit 15.1.1 Easy took 90.2 s and Hard took 87.5 s.
