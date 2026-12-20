# M11 · Career data and world gates

The [career importer](../../crates/nfsmw-formats/src/event_barriers/career.rs)
reads the supplied PC files at runtime. It shares M9's package index,
relocations, attribute ancestry, vector checks, event names and preset reader.
The engine never writes to the installation. The following measurements use
the image and data hashes in [M9 data](M9-DATA.md). The code distributes no
game database, original mesh or transcript.

## Installed records

| Source | Result on this installation |
| --- | --- |
| `GLOBAL/gameplay.bin` | 15 numbered career bins, 131 regular races, 37 rival races, a separate final pursuit and five drivable opening events |
| Milestone folders | 55 chase objectives and 39 speed cameras. Each has a spawn reference, threshold and bounty award. |
| Rewards and unlocks | 84 markers in 14 groups of six. 73 referenced upgrades. The final bin has an empty reward folder. |
| Challenge Series | 70 records, 102 directed unlock links, 35 race definitions and 35 pursuit definitions. The pursuit grids reference 205 police markers in total. |
| Menu gates | Four safe houses, eight custom shops and three car lots with individual positions, radii, respawn transforms and rank values. |
| `GLOBAL/GLOBALB.BUN` | Every rank and challenge resolves a named preset to a model in chunk `0x30220`. The installed race test checks each showdown opponent against its bin's boss. |
| `LANGUAGES/English.bin` | 15 aliases, names, strengths and biographies. All 70 challenge titles and descriptions, plus four bonus car unlock hints. |

The six-mode M9 catalog also contains test and collector events. Career
membership follows the explicit lists. The 168 standard and rival race IDs
are disjoint and all resolve to M9 events. A bin's boss reference can lead
to a collection with another bin's prefix. Several collection names differ
from the English names, so biographies and aliases use
`BLACKLIST_RIVAL_%02d_*` language keys. The [language reader](../../crates/nfsmw-formats/src/language.rs)
uses the extended code-point map in the supplied English chunk, including
curly quotation marks in the biographies. The ASCII-only API remains strict.

### Gameplay fields

Hexadecimal field IDs below are the bytes' semantic interpretation on this
build. A role inferred from the values and their links does not establish a
native symbol spelling or the exact original frontend behavior.

| Field | Decoded role and checks |
| --- | --- |
| `6ce23062`, `a5f39dc7`, `416a8409` | Bin number, boss reference and PresetRide. The resolved character must be a boss. |
| `d617fedc`, `6dd4b98b`, `d3657d92`, `e8c24416` | Required race count, milestone count, cumulative bounty and heat ceiling. The first three use integer words, the ceiling uses a float. Counts must be achievable from distinct references. |
| `a7ef40ef`, `d5a174aa`, `64273c71` | Regular events, rival sequence and next event. Every adjacent pair of showdown records agrees with its predecessor's next reference. The last bin contains five races followed by the pursuit. |
| `d8baa07b`, `ab0179f4` | CashValue on events and cash amount on bonus markers, both integral floats. The final five races each store zero, the subsequent pursuit stores 200,000. |
| `916e0e78`, `baf89280`, `d267facc` | Children of the reward or objective folder, explicit upgrade array on the bin and level on each upgrade. The reader excludes similarly named orphan rewards in individual race packages. |
| `704f72e8`, `8445af47`, `8e1904c7` | Chase stat, target and bounty award. Ghidra output for `0x5ee250` reads the stat, bin and target together. `0x5d9de0` reads the same target key. The alternate float `3b9bbfc2` is unused here. |
| `c3710777`, `ddf411f5` | Speed target interpreted as km/h and associated spawn marker. Four camera spawns inherit their heading. Each camera carries a separate radius and position. |
| `c0eeb909`, `e4211f4f`, `f5a03629` | Player preset, starting heat and heat ceiling. One tollbooth inherits 10 from the base race, while pursuit challenge ceilings range from 5 to 7. |
| `4e90219d`, `d686d61e`, `f124b151` | Pursuit challenge target, police vehicle and ordered start markers. Starts can be as far as 186 m from the player. Four early challenges inherit the vehicle from their base class. |
| `64893da8`, `2241f4cd` | Menu trigger array and separate respawn marker. Surface alignment still belongs to the driving system. |

The importer resolves the stat through the owning package, including event
overrides. The misleading `milestone_cops_destroyed` class selects bounty.
Challenge 44 inherits from a similarly named parent, then overrides the stat
to six spike strips. Its English heading independently identifies spike
strips. Timing goals use seconds in the data. The corresponding English
challenge prompts use minutes.

Each non-final reward group has three backroom parts, a pink slip and two
additional rewards. The other rewards include seven cash bonuses, seven
extra strike slots, five impound releases and nine jail passes. One group
contains two different cash bonuses. The importer preserves individual
entries and their source order. The engine maps the part names `body`
and `vinyl` to the corresponding `bodykit` and `vinyls` upgrade families.
The stored list does not establish the original marker shuffle or RNG.

## Challenge Series

The position in `race_bin_challenge.a7ef40ef` is the one-based display
number. The language index `db89ab5c` follows a different ordering. For
instance, positions 1 and 2 select language rows 32 and 1. The importer
translates outbound `fc8995c8` references into display numbers and rejects
missing links, duplicates and backward edges. The two English
`CHALLENGE_SERIES_UNLOCK_MSG_*` prompts support either of two preceding
events or a single preceding event.

* Positions 1 and 2 set `ea855eaf`. Every regular event through 68 is
  reachable from them. Neither special event has an incoming link.
* Position 69 uses the sponsor race identifier and language row 31.
  The installed executable at `0x652f70` references a two-entry code
  table starting at `0x8f8520`. Its first code matches the event suffix.
  `0x5a32e1` uses the `BK_RACE_UNLOCK` message key. The description
  grants access to unique performance parts. The catalog records this
  separately from ordinary career upgrade unlocks.
* Position 70 sets both `ea855eaf` and `637584fe`. The latter flag also
  appears on the three collector races. Its label indicates the Black
  Edition. It specifies a 500,000 pursuit bounty and six SUV markers at
  heat 7. The edition flag establishes content type. This reader does
  not infer an installation entitlement from unrelated user settings.

The frontend dispatch at `0x7a3c00` compares preset hashes and returns
language label keys. The reader joins the hashes to the installed preset
table and resolves those hints from the user's English file.

| Preset hash | Model | Hint key | Stated condition |
| --- | --- | --- | --- |
| `cb6aaf2f` | SL65 | `bd8bac91` | Complete event 68 |
| `2cf385b2` | 911GT2 | `bd8bac92` | Complete every event in the series |
| `03a94520` | BMWM3GTRE46 | `bd8bac93` | Win career |
| `2cf370f0` | CORVETTEC6R | `bd8bac94` | Reach 100% game completion |

This verifies the model-to-hint mapping. The precise completion denominator,
the special events' inclusion in that denominator and the original runtime
grant path remain separate questions. A roster unlock does not establish
that the car becomes a free garage purchase.

## Story and world activation

The opening follows explicit next links from `16_1_0_partial_dday`
through the three intermediate races to `16_2_1_d_day_intro`. The sequence
passes through a non-racing NIS shell between the fourth and fifth races.
The catalog retains both plane triggers and car markers, including the
two calls, the engine failure plane and police spawns. See [media](M11-MEDIA.md)
for movie keys and playback coverage. Reading the shell does not reproduce
the shell's animation.

The [world gate implementation](../../crates/rockport-runtime/src/racing/environment.rs)
uses the M9 track catalog, animated texture bank and finite CARP wall
rectangles. The six distinct `BARRIER_LOCKED_*` groups contain 32 visual
modules and 30 collision rectangles. Free roam and career objectives activate
the current bin's list. Bin 15 selects 26 rectangles, bin 12 selects 15 and
bin 8 selects none. Regions change with those lists. AI navigation around
the regional closures has not been independently validated.

The final pursuit starts at track XYZ (4341.374, 48.705, 10.891). The
barrier trigger lies at (−365.572, 3004.641, 188.347), the win plane at
(−960.903, 2647.334, 208.827) and the loss box at (−988.521, 2627.052,
200.107). The two planes inherit width 50. The box stores dimensions
(30, 50, 60). `Gate` exports its lateral width. The bridge timer is not
established by this record. It stores a zero time limit.

The associated `SCENERY_GROUP_DOOR` key `87de8337` resolves to group 71
and five placements in disks 135 and 902. Group 71 also gates walls far
from the bridge. Rockport restricts this activation to the disks owning
these placements, yielding 20 rectangles in disk 902. This filter is an
engine adaptation. The open state removes those faces from the session's
collision layers and hides the individual placements through the existing
instance update path. Each reload retains their identities. Timed closure
changes preserve the other session colliders and sector residency.

### Escape approach

The [bridge test](../../crates/rockport-runtime/src/career/trial/bridge_tests.rs)
uses the installed race BMW and the 120 Hz player input and dynamics path.
It starts stationary on the real road at the door and, separately, on
the last straight. Preloading the intervening collision sectors isolates
the experiment from streaming delays and traffic. The door and ramp runs
are separate tests of local access. This test does not drive the intervening
curves or simulate the five-minute chase.

From a standing start 30 m before the barrier, the car crossed the
`barrier_area` marker at 104.43 km/h. The closed door stopped it 1.52 m
beyond this marker. With the collision group removed the car traveled
more than 80 m beyond it.

The normal of the win plane in engine coordinates is approximately
(−0.8425, 0, 0.5387). Its dot product with the horizontal direction to the
lower marker is 0.998. The active trigger accepts up to 25 m on either side
and less than 12 m of vertical deviation. The vertical tolerance is an
engine choice. The lower marker is a box in the database. The runtime uses
its center, orientation and lateral width for a plane test.

The win plane crosses the upper ramp about 22 m before takeoff. The
career observer hands control to the ending sequence at this line. The
test continues driving past the line to measure the physical gap. From
180 m back at full throttle, the BMW crossed at about 185 km/h and
passed 15.1 m over the lower marker in flight. It landed on the upper
road about 76 m beyond the win plane. A half-throttle run from 25 m back
crossed the win plane at about 47 km/h and passed just 10.2 m above the
lower marker, tripping the lower plane. In normal career play, passing
the win plane in the escape direction while the bridge is open ends
the pursuit before either landing. This test establishes the physical
reachability of the triggers. The executable's exact handoff conditions
have not been established.

## Career starts

The 145 starts outside the M9 race grid include the 94 objective markers,
15 site exits, 35 pursuit challenges and the final pursuit. Two markers
exposed differences between scenery bounds and the actual road. The first
bin 4 camera start is over a road belonging to disk 1806, 78.45 m from
that disk's scenery bounds. Challenge 64 places its car marker at a height
of 137.05 m. The road on disk 250 is at 91.68 m, consistent with the
directed lane center at 91.52 m.

The [project loader](../../crates/rockport-runtime/src/project.rs)
includes the disks owning the same local road polygons used by streaming,
alongside the nearby collision sectors used at M9 grid starts. A bounded
vertical probe aligns a career marker to the installed road at the original
horizontal coordinates and heading. The extra search reaches 64 m below
the marker. These are Rockport placement rules. The executable's own
vertical placement policy remains unverified. Editor placements and race
grids retain their separate behavior.

## Reproduction

Set `NFS_MW_ROOT` to the supplied installation, then run

```powershell
cargo test --offline --locked -p nfsmw-formats --test career_catalog --test race_catalog -- --include-ignored
cargo test --offline --locked -p rockport-runtime --lib installed_career_gates -- --ignored
cargo test --offline --locked -p rockport-runtime --lib installed_bridge_run -- --ignored
cargo test --offline --locked -p rockport-runtime --test career_spawns -- --ignored
```

The [catalog test](../../crates/nfsmw-formats/tests/career_catalog.rs)
checks the installed joins and challenge reachability, then corrupts a
copy of the opening chain in memory to check cycle rejection. The gate
test checks the three region states, all five switchable placements after
load and reload, and 40 bridge collision triangles. These checks exercise
the CPU scene and collision data. Original-game runtime timing, GPU footage
of the jump and a player-driven clear require separate evidence.

The [start test](../../crates/rockport-runtime/tests/career_spawns.rs)
checks all four wheel positions for every dealership and rival model plus
the race BMW at each objective and site exit. Pursuit challenges use the
assigned vehicle, and the escape uses the race BMW. This covers 3,633
placements across 40 models. The headless test reuses sector collision
worlds. It does not load every sector's visual scene or simulate AI.
