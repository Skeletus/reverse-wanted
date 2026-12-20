# M9.1 · Race data and native race setup

The [race reader](../../crates/nfsmw-formats/src/event_barriers/races.rs) imports the six requested modes from the installed PC files. It shares the [gameplay VPAK reader](../../crates/nfsmw-formats/src/event_barriers.rs) used by navigation and safehouses. The [installed catalog test](../../crates/nfsmw-formats/tests/race_catalog.rs) checks the joins below. The counts measure data coverage. Driving, rendering and opponent completion need separate runtime checks.

## Measured coverage

| Mode | Native ID | Definitions |
|---|---:|---:|
| Sprint (`p2p`) | 0 | 53 |
| Circuit | 1 | 33 |
| Drag | 2 | 11 |
| Lap knockout | 3 | 20 |
| Tollbooth | 4 | 68 |
| Speedtrap | 5 | 32 |
| **Total** | | **217** |

The 217 unique event IDs include five introductory events in `gpcore`, 35 challenge races, three collector races and six `race_bin_opm` test or online definitions. The presence of a definition does not establish that the original retail menu exposed it. Pursuit-only challenges, movie shells and the other mode IDs in the executable lie outside this six-mode count.

| Recovered link or field | Installed result |
|---|---|
| Primary grid and finish | All 217 pairs resolve. 23 events also contain a reverse marker pair. Separate reverse definitions count as distinct events when they have their own ID. |
| Ordered checkpoint array | 1,990 entries, including 264 time bonuses and 10 proxy checkpoints. One developer test has no checkpoint array. |
| Speed camera array | 197 references across 32 events. A distinct trigger list supplements the sparse route anchors. |
| Barriers | 7,303 group-name references across 215 events. Two developer tests omit the array. Matching each group against actual road closures happens in the world graph. |
| Opponent slots | 348 references. All resolve to characters or bosses. 47 have a PresetRide and 10 have a scripted car marker. Three collector races omit the opponent array. |
| Drag traffic | 194 referenced spawn triggers. The package for event 2.7.1 contains three other trigger objects outside the active array. |
| Police | 71 events inherit or set CopsInRace to true. |
| Race length | 46 definitions inherit zero. Treat those lengths as unavailable. |
| English track names | 175 exact language-key joins. The others are challenges, an intro fragment and test or online records. |

## Evidence and data interpretation

The files below were read from the supplied installation. All addresses are virtual addresses in the supplied x86 image. The native findings come from focused headless Ghidra 12.2 disassembly and decompilation using [M5Focused.java](../../tools/M5Focused.java) with explicit entry points, library loading disabled and no default auto-analysis. This pass does not establish runtime timings or dynamic call coverage.

| File | SHA-256 |
|---|---|
| `speed.exe` | `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c` |
| `GLOBAL/gameplay.bin` | `6eb317c578ab44176fa0bdd2d1b530bf4dfbae0f648980ee3af72212ae391314` |
| `GLOBAL/GLOBALB.BUN` | `a5c9a3d5365117637ab815fb16a28dfc65d6e44857b008fded219f298052e58c` |
| `LANGUAGES/Labels.bin` | `026a263809c3fae7b32a2c68a3dd24df3dc2a120e175032200c79935f5f9eb25` |
| `LANGUAGES/English.bin` | `fbccd382887b18c042f24f692d4e9e247cecf5782dc0855cd0357c869d1068da` |

The VPAK directory has 272 packages. The reader joins 6,293 class `0x5cea9d46` records by collection ID. A record's parent can supply missing values from another package, particularly `gpcore`. Arrays use the owning package's relocations with a four-byte stride. Their stored order matters. For example event 10.7.3 references three route checkpoints even though its package contains seven checkpoint objects.

The names in the table are candidate field spellings that reproduce the stored Jenkins hashes exactly. For unresolved spellings, the description gives the observed role. Collection IDs require case-sensitive hashing for three mixed-case events. One event, 11.2.1, has a truncated Name. Combining its package and short filename recovers the stored collection hash. The reader checks the hash before accepting this repair. The introductory events use unqualified collection IDs and the reader exposes a `gpcore/` prefix for navigation.

| Field or inferred role | Key | Interpretation |
|---|---|---|
| Name, EventID, short filename | `3e225ec1`, `a78403ec`, `93fd9fda` | Text relocations |
| Mode string | `0f6bcde1` | `0x5faa20` searches eleven names at `0x8f5cd8`. Four introductory sprints and two knockouts supply mode overrides on circuit ancestry. Five test events have empty strings. The importer falls back to their parent classes. |
| NumLaps, RaceLength | `0ebdc165`, `7c11c52e` | Integer laps and float event distance. Circuit defaults to three laps, p2p to one. |
| Grid, finish | `e43b2ccc`, `b0a24adc` | References to startgrid and finishline |
| Reverse grid, finish | `fd945479`, `7c7cf20f` | Alternate pair read together by `0x5fd370` |
| Checkpoint, SpeedTrapList, Barriers | `34aae3fc`, `822179d1`, `e244f26b` | Separate ordered arrays |
| Position, Rotation | `9f743a0e`, `5a6a57c6` | Track XYZ and degrees. Rockport uses (X, Z, −Y). Forward in Rockport is (cos θ, 0, −sin θ). |
| Dimensions, Radius | `6d9e21ad`, `39bf8002` | Local dimensions or radial trigger. `0x601790` halves dimensions for bounds and doubles radius to diameter. The reader reports lateral width. |
| TimeLimit, TimeBonus | `7585f041`, `f52cc30e` | Float seconds at start and integer seconds at individual time-bonus checkpoints. Three bonus gates inherit 30 seconds. Event 10.4.1 starts at 55 and awards 65, 75, 30 in array order. |
| Opponents, SkillLevel | `5839fa1a`, `3b798aa2` | Array of character references and integer skill |
| BossRace, CashValue | `ff5ee5d6`, `d8baa07b` | Event flag and float cash amount |
| PresetRide, CarType | `416a8409`, `f833c06f` | Preset and model references in the character record |
| DifficultyLevel, CatchUp | `88a7e3be`, `10db04e6` | Integer difficulty and enable flag |
| CatchUpOverride, CatchUpSkill | `9eb17c1e`, `8069b5a9` | Override flag and numeric text. The override flag is false in all 217 installed records. |
| TrafficLevel, CopsInRace, CopDensity | `c64bc341`, `3918e889`, `dbc08d32` | Integer level, police flag and integer density |
| ForceHeatLevel, MaxHeatLevel | `e4211f4f`, `f5a03629` | Integer floor and float cap. The cap can exceed the engine's ordinary pursuit range. |

Track names use the engine's multiply-by-33 hash initialized to all ones on `TRACKNAME_` plus the uppercased EventID with periods replaced by underscores. Only ASCII strings supported by the existing language reader are returned. The 35 additional track labels in the supplied table do not by themselves establish extra race definitions.

## Native setup, scoring and traffic

- `0x5fef30` reads start, finish and intermediate points with corresponding directions. `0x5fad10` and `0x5fae00` resolve the grid through `0x5dcca0` and `0x5dcd00`. The native intermediate vector uses (−Y, Z, X). Rotation is scaled by −1/360 before the turn helper. Road paths between the sparse markers must still be planned. Checkpoint rotations represent local headings and may differ substantially from straight chords between neighboring anchors.
- `0x5fd370` can resize the Opponents array, repeating source entries cyclically or filling an empty source with `character_smart` (`0x9f3b88c5`). `0x61dbe0` skips the normal opponent registration loop for mode 4. `0x601f90` appends a 0x194-byte participant record.
- `0x61de7b` checks a character reference at key `0xfb84be75`. Its nonzero branch reads carmarker Position and Rotation. Ten such slots occur across six intro and test events. The ordinary branch reverses the starting forward vector for the road lookup at `0x61dd9c`, calls the [road advancement routine](M7.4-TRAFFIC-DECISIONS.md) with 7.0 at `0x61e0fb`, reverses the sampled tangent, and adds a perpendicular offset. The initial lateral scalar is 1.5 at `0x61de49` and flips sign at `0x61e236`. Matching the exact lane and junction selected on every grid is unverified.
- The supplied English keys `TUTORIAL_SPEEDTRAPRACE_PAGE2_A` and `_B` describe cumulative speed scoring and a penalty for trailing after the first finish. `0x6058b0` can finalize mode 5 through `0x6021b0` and rank via `0x5fde80`. `0x6007b0` estimates finish time from elapsed time divided by progress fraction when progress exceeds 0.1 percent. Its mode-five branch for a nonzero participant reference calls `0x5dc6d0` when the estimate exceeds elapsed time. It subtracts that difference multiplied by the integer read via `0x5da150`. That key, `0x26fd42b0`, is 10 in all 32 speedtrap events. The accumulator at participant +0x120 clamps at zero. A continuous deduction of 10 score units per second after the leader finishes is an independent interpretation. This pass did not establish the original live update cadence or unit conversion.
- `0x60dbd0` starts with TrafficLevel via `0x5fabb0`, applies a positive override at `0x5e161bba`, then zeros ambient traffic in drag. It also applies the greater of existing heat and ForceHeatLevel. `0x442d00` reads the cap through `0x5fc2c0` or `0x5fc440` depending on the event branch.
- Drag's separate `0xfdfe1c3e` array points to `trafficspawntrigger` objects inheriting `spawntrigger` and `radiustrigger`. Each has a center, heading, radius, InitialSpeed (`0x0a91596d`), TrafficCharacter (`0x797d9654`) and TargetMarker (`0x8fc356fb`). Radii range from 130 to 360 and raw speed settings from 20 to 50. Event 10.7.3's second trigger points nearly east to a separate marker about 65 m away. Spawning a car at this center when the player enters the radius is plausible. This pass found no direct literal references to these four keys in the executable. Spawn timing, exact placement, target routing and speed units remain unresolved.

## Opponent selection and skill

`0x5e8e60` reads CarType and PresetRide. The preset path looks up a hashed name at `0x748130` and falls back if the lookup cannot supply a car. The [M1 preset probe](../../tools/livery_preset_probe.py) identified chunk `0x30220` in GLOBALB.BUN. Its 82 rows have stride 0x290, model at +8 and preset name at +0x28. All 47 authored opponent presets resolve. The remaining 301 slots have no fixed model in those fields. Their runtime selection can vary. The importer exposes the preset binding and leaves upgrades and paint to other systems.

For context 2, `0x61dbe0` finds the largest character scalar `0xb1ece070` and seeds three channels with it. `0x60d580` takes componentwise maxima with values queried through vehicle slot +0xd4. `0x61d8e0` calls `0x603eb0` to raise these channels by 0.2, clamped to [0,1]. `0x684610` tests for overlap between the resulting range from zero and candidate ranges. The caller also applies a flag at `0x6df0abfe` and shuffles candidates before taking up to three. The importer exposes the seed as performance_floor. It is a floor on the search input. Candidate selection can return a lower-rated vehicle. The channel identities, dynamic candidate inventory and precise upgrade matching remain unresolved.

| Career bin | Referenced skill range | Character seed range | Preset model when specified |
|---|---:|---:|---|
| 15 | 0 | 0 | GTI |
| 14 | 10–15 | 0 | IS300 |
| 13 | 15–20 | 0.05 | SUPRA |
| 12 | 20–25 | 0.1 | RX8 |
| 11 | 25–30 | 0.2 | ECLIPSEGT |
| 10 | 35–40 | 0.3 | CAYMANS |
| 9 | 40–45 | 0.4 | LANCEREVO8 |
| 8 | 45–50 | 0.4 | MUSTANGGT |
| 7 | 50–55 | 0.5 | CLK500 |
| 6 | 55–60 | 0.5 | GALLARDO |
| 5 | 60–65 | 0.6 | CORVETTE |
| 4 | 70–75 | 0.6 | VIPER |
| 3 | 75–80 | 0.7 | DB9 |
| 2 | 80 | 0.8 | SLR |
| 1 | 80 | 0.8–0.9 | BMWM3GTRE46 |

The containing package defines the bin for this table. Event code prefixes can differ from that package. A character's Name text can also differ from its collection key. The importer uses the numeric reference to obtain the character's actual settings.

### Native difficulty and catch-up

The following is static evidence about a controller. The eventual conversion to physical driver controls and the effect on lap times require separate measurements.

- `0x5fac10` splits DifficultyLevel below 34, 34 through 66, and 67 or higher. `0x408e30` in context 0 uses the triplet 0.15, 0.40, 1.00 at `0x890724` with catch-up or 0.15, 0.40, 0.80 at `0x890730` without it.
- Context 2 uses SkillLevel through `0x404990`, scaled by 0.01 and clamped to [0,1]. `0x5dc1a0` loads a signed profile short scaled by 1/32767 and clamped to [−1,1] into +0x449c. Given skill s and modifier m, `0x408e30` uses linear interpolation through `0x6533b0` to compute `clamp(s + m * k, 0, 1)`. For positive m, k runs from 0.5 to 1.0. Otherwise k runs from 0.5 to 0.25. `0x5ff2e0` contains conditional result-dependent updates and a write through `0x5db470`. Persistence of these updates is unverified in the independent engine.
- `0x5ffcc0` loads the text curves and weights for the override path, with a maximum of eleven samples per curve. `0x5ff990` checks CatchUpOverride via `0x5fc800` in context 2. All 217 supplied records inherit false. CatchUpSkill values alone do not establish that this alternate branch executes.
- In the ordinary branch, context 0 requires CatchUp and uses d = 0, 0.5 or 1 by difficulty. Context 2 forms d = clamp((1 + m) / 2, 0, 1), then moves d halfway toward 1 for BossRace. The curve pairs below are mixed by d after interpolation at race progress. The controller divides twice a signed input at +0x7c by the first result, bounded below by 100, and adds two terms weighted by 0.00005 and 0.01. It clamps this signal to [−1,1] and writes a second output scaled by the gain. Input units and downstream physics effects are unresolved. These constants provide no direct evidence of a speed multiplier or altered tire grip.

| Table | Address | 0% | 25% | 50% | 75% | 100% |
|---|---|---:|---:|---:|---:|---:|
| Divisor A | `0x8a3774` | 1000 | 900 | 750 | 600 | 800 |
| Divisor B | `0x8a3788` | 300 | 275 | 250 | 150 | 250 |
| Gain A | `0x8a379c` | 0.75 | 0.75 | 0.75 | 0.50 | 0.25 |
| Gain B | `0x8a37b0` | 0.75 | 0.75 | 0.75 | 0.75 | 0.25 |

## Installed grid validation

The [headless grid tests](../../crates/rockport-runtime/src/racing/grid_tests.rs) load the road graph and the same sector inventory as Drive. For each event, the nearest sector comes first, followed by nonempty collision sectors within 45 m of the nominal player slot. The tests reuse indexed collision worlds. The BMW's wheel contact points use Drive's attribute conversion and width adjustment. Rivals use their individual installed vehicle configurations. The tests omit camera geometry, rendering, traffic and vehicle motion.

All 217 events built a course. The normal field produced 568 supported vehicle starts, comprising 217 BMW player starts and 351 rivals across 21 models. Three collector definitions without authored opponents each received one rival from the engine's defaults. The scan read 350 sectors. Compared with the nominal slots from `Course::grid`, no vehicle needed a horizontal move exceeding 1 cm during support selection. The final wheel-supported height differed by over 2 m for 106 slots. The largest change was 6.75 m downward for the fourth slot of `race_bin_05/5_5_1_speedtrap`.

Two fourth slots exposed steep uphill grids in the first pass. `race_bin_02/5_5_1_r_speedtrap` needed 6.73 m of additional height, and `race_bin_10/10_3_2_knockout` needed 4.55 m. A second ground probe extending 8 m above and below the candidate on a miss now resolves these at the original horizontal position. This is an independent placement rule. The result checks wheel support for the default field. It leaves custom fields, possible overlapping decks, car-to-car clearances and actual lap completion to other checks.

## Marker projection audit

The importer preserves original positions. Course construction independently selects a connected road and places timing controls on it. These measurements compare each original center with the resulting control center in meters. For the grid they compare the original anchor with the sampled route at the starting distance, before any slot offsets. Camera IDs retain their one-based index in the original array, even when their order changes along the road.

| Marker | Count | Median 3D | 95th percentile 3D | Largest 3D | Largest horizontal | Horizontal over 10 m |
|---|---:|---:|---:|---:|---:|---:|
| Grid anchor | 217 | 3.989 | 11.765 | 158.582 | 17.087 | 4 |
| Checkpoint | 1,990 | 0.406 | 7.176 | 36.628 | 4.837 | 0 |
| Finish | 217 | 0.327 | 3.260 | 184.735 | 184.275 | 1 |
| Camera | 197 | 0.084 | 1.414 | 23.863 | 15.094 | 1 |
| All | 2,621 | 0.405 | 7.904 | 184.735 | 184.275 | 6 |

Only one control moved more than 25 m horizontally. `race_bin_opm/20_2_2_habib_test` is a developer sprint with no intermediate markers. Its finish lacks explicit dimensions and rotation. The selected road places the finish at (3569.265, −13.038, −685.137) from an authored center of (3612.479, 0.000, −506.001) in engine coordinates. The 184.735 m displacement includes 184.275 m horizontally. The 225 m search radius allows this exceptional projection. The original intended finish remains uncertain. The audit uses a 25 m horizontal regression threshold for every other marker.

The first audit caught a branch that missed the last camera in `race_bin_06/6_5_2_speedtraprace`. Entry 7 of eight references points to `speedtrap8`. The first route displaced it by 474.552 m horizontally. Course construction now adds a camera as a routing constraint if the initial route misses it by over 30 m horizontally. After the routing corrections the horizontal shifts were 0.005 m for checkpoint 8, 0.004 m for this camera and 0.004 m for the finish. The largest horizontal camera displacement is 15.094 m at entry 4 in `4_5_3_speedtrap`. The largest camera displacement in three dimensions is 23.863 m at entry 5 in `5_5_1_speedtrap`, mainly a change in height.

Five further markers moved over 25 m in three dimensions, mainly in height. The `6_1_1_circuit` grid anchor is 158.578 m above the selected road with a 1.099 m horizontal difference. The `8_5_2_speedtrap` grid anchor is 37.646 m above its road. Two references to the same point in `7_2_2_p2p` and `7_2_2_r_sprint` differ by 36.628 m in height. Checkpoint 3 in `9_7_1_drag` differs by 32.678 m in height. Differences can reflect large trigger volumes or a choice of road level. These measurements alone do not establish that the route follows the original road through each junction.

## Event closure and route audit

### Verified native decisions

Focused Ghidra disassembly of the same executable confirmed the [M7.1 navigation evidence](M7.1-NAVIGATION.md). At `0x7889d0` the program clears bits 12 and 13 of each 22-byte RNsg segment. It tests candidates through `0x76d7a0`, checks the road at offset 6 against exemptions, then sets bit 12 or 13 according to a byte at barrier offset 18. The intersection routine samples the road curve with at least four intervals and passes the two horizontal coordinates to `0x722980`. At `0x788040` a restricted search rejects consecutive bit-0 connector segments and invokes `0x773b60`. That helper checks one-way bit 6 and the two closure bits in modes 2, 3, 4 and 6. Some branches also test bit 7 and query a separate eligibility function or table. These findings establish route constraints. The exact exemption list, search mode and stochastic shortcut policy chosen for each opponent remain unresolved.

### Independent corrections and retests

Initially 12 Tollbooth definitions used 18 unrestricted legs. Six distinct course configurations each appeared twice. The [route selector](../../crates/rockport-runtime/src/racing/course/connect.rs) now minimizes the count of unrestricted legs before comparing distance and gate alignment. A long valid detour therefore wins over a short blocked connection. The route test fails on any remaining unrestricted leg. The fallback counter is still available for diagnosing other installations.

| Affected definitions | Evidence and correction |
|---|---|
| 1.4.2, 6.4.2, challenges 34 and 18 | `BARRIER_SPLINE_584` spans heights 119.22–125.23 m. Its planar chord crosses both the upper junction and segment 1604 on road 1020 at 105.80 m. The engine now tests the interpolated crossing height against the installed model group's vertical bounds. The lower road stays open. |
| 2.4.3 in both directions, challenges 31 and 33 | A short connector on segment 4877 crosses `BARRIER_SPLINE_807`. Legal alternatives were longer than the old 600 m penalty allowed. The shared checkpoint's horizontal offset fell from 13.817 m to 0.113 m with the valid route. |
| 2.4.1, 10.4.1, challenges 29 and 08 | Connector 1038 at `BARRIER_SPLINE_296` bends across the outside of its turn and returns. Connector 1263 at `BARRIER_SPLINE_195` does the same in 10.4.1 and challenge 08. The engine uses the inside of the same turn, preserving the endpoints and elevation. Maximum sample displacements were 3.204 m and 2.922 m respectively. |

The deck check allows 3 m below or 2 m above a model group's span for vehicle height and differences between road and collision surfaces. Explicit lines without height metadata keep the planar test. The inner turn correction applies only after a complete restricted route fails. Both junction endpoints must be on the same side of every intersected navigation line. The corrected samples must stay within half the narrower road profile less 1 m, capped at 3.5 m. Three smoothing passes round the bend. Both the navigation lines and actual CARP wall endpoints must be clear before retrying the restricted search. The engine leaves explicit closures intact. These are independent geometry rules.

The circuit audit identified a direct chord across `BARRIER_SPLINE_725` in 6.1.1. The finish-to-grid road exceeded a previous 500 m cutoff. The course now follows the full restricted road and errors if the seam has no valid connection. A separate wall audit found two physical panel crossings in group 227 on `challenge_burgerking`. The engine now tests active CARP panels against the actual driving polyline when choosing a route. The resulting alternative added approximately 8 m and cleared both walls.

Navigation and scenery share the group hashes and reflection flags resolved from the event. The installed 10.2.1 sprint joins 36 group switches to 82 navigation lines. Scenery consumes the same switches without reopening the gameplay package, and camera-guided retries reuse the assembled scenery.

Installed driving trials exposed stalls or rollovers near one-way drops on roads 20, 15 and 858, an obstructed section of road 302 and a westbound exit on road 1088. The route search adds 35 m of cost for directed edges 12574, 12644, 6062–6067, 6742 and 9895. Those branches remain eligible. The cost only affects road selection. Vehicle speed, steering, grip and distance reported to the director use the normal simulation. This preference is specific to the tested road network.

On reverse Circuit 5.1.1 the shortcut ending in edge 6742 leads to a drop of about 4 m. A stock Ford GT on Normal came to rest at 2,174.5 m with no load on any wheel. Using the through road added 9.1 m to the lap. The [installed driver check](../../crates/rockport-runtime/src/racing/driver/tests.rs) now requires that car to complete the revised lap. The [driver report](M9-DRIVERS.md) also covers the successful 10.2.1 alternate. Isolated completion does not establish how the original drivers selected these branches.

The final scan traversed the ordered controls in all 217 events with zero unrestricted legs, zero same-level navigation line crossings and zero centerline intersections across 84,112 active wall references. The geometric traversal feeds samples directly to the director. It does not measure vehicle clearance away from the centerline or establish that an opponent can complete every race.

## Checks

Run `cargo test --offline -p rockport-runtime --lib -- racing::course::installed_routes racing::grid_tests racing::environment::installed_barriers --ignored --nocapture` with `NFS_MW_ROOT` set to repeat all four route, grid, marker and physical barrier audits. All passed on the supplied installation. The `MARKER` lines give event ID, type, one-based source index, 3D displacement, horizontal displacement, signed change in height, original center and projected center. All distances are in meters. All five native navigation tests passed with `cargo test --offline -p rockport-world --lib navigation::native::tests -- --include-ignored`.

Run `cargo test --offline -p nfsmw-formats --test race_catalog -- --include-ignored` with `NFS_MW_ROOT` pointing to the installation. Both tests passed, including the complete catalog and every event-to-barrier name lookup. The default format suite passed 42 tests. Enabling every ignored test exposed two unrelated tests in `collision.rs` that open a hardcoded D-drive path on a C-drive installation. Filtering `collision::tests::original_sector_141` and `collision::tests::original_rosewood_collision_inventory` left 61 passing format tests. No installation files were modified.
