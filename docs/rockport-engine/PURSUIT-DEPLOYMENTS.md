# Special pursuit deployments

Free roam has separate slots for an incoming SUV wave and an elite officer
called Meridian. The normal police pool keeps its full capacity. Both
deployments use the existing police chassis, damage, contact, sight, recovery
and rendering paths. The authored fleets in Pursuit Testing Grounds retain
their selected vehicles.

## Local data

The installed `GLOBAL/ATTRIBUTES.BIN` checked here has SHA-256
`3d0362f2c052b2f93576852f504cb7806b14eefbf83b8531d45dc1d430ec6337`.
In VPAK class `0x551e22b3`, the Cops array has a 24-byte stride. The model
key is at +8 and the count at +16 in each active entry.

| Heat | Collection | Layout offset in attribute data | Active entries |
| --- | --- | --- | --- |
| 6 | `0xb8f1f245` | `0x3bc90` | 8 COPSPORTGHOST, 1 COPHELI, 2 COPSUVPATROL |
| 7 | `0xf3e10b20` | `0x3b948` | 6 COPSUVPATROL |

[The profile reader](../../crates/rockport-assets/src/pursuit_profiles.rs)
resolves the layouts through the relocation table. At Heat 6 the wave uses
the additional COPSUVPATROL entry and its count. Heat 7 uses that model as
its primary fleet. The light and heavy waves, officer identity, tactics and
timings below are project design choices. These rows alone do not establish
how the original executable schedules encounters.

## Free roam rules

| Heat | Incoming wave | Minimum repeat delay | Meridian | Maximum roadblock cars |
| --- | --- | --- | --- | --- |
| 1 | None | — | No | 0 |
| 2 | None | — | No | 2 |
| 3 | 1 COPSUVL | 60 s | No | 2 |
| 4 | 2 COPSUV | 52 s | No | 3 |
| 5 | 2 COPSUV | 44 s | Yes | 4 |
| 6 | 2 COPSUVPATROL | 36 s | Yes | 4 |
| 7 | 2 COPSUV | 28 s | Yes | 4 |

The [special-unit scheduler](../../crates/rockport-runtime/src/police_special.rs)
advances while a sighting is current and no roadblock is active. Starting at
Heat 3, the first wave becomes eligible after nine seconds. It requires a
forward prediction at 14 m/s or more. A failed placement retries after
0.75 seconds. Both cars in a pair have to fit on supported road out of
camera view, with 20 m between their predicted lane positions. A surviving
SUV must retire before another wave arrives.

For ten seconds the SUVs approach from ahead and delay new roadblocks.
The closest eligible SUV can commit to a head-on pass. The second keeps its
route. Search, abrupt turns, braking and vehicle recovery can interrupt the
approach. After the pass the SUVs join the ordinary formation.

Meridian can enter once per pursuit after four eligible seconds at Heat 5
or higher. The car joins from behind, follows the player through forks and
can take a rear-quarter contact assignment at moderate speeds. A failed
placement retries after one second. The scanner announces each deployment.

## Roadblocks

The [roadblock planner](../../crates/rockport-runtime/src/police_block.rs)
fits the available cars to the estimated width. Each car occupies 5.5 m.
The opening reserves 3.15 m of clear road plus 3.6 m for an optional strip.
On broad roads, outer cars stand 3.5 m farther down the road. Layouts can
mirror the opening. A collision with a holding unit or a tire crossing the
strip cancels clean-pass credit. Passing on a different deck or skipping
the crossing by teleport also disqualifies the pass.

## Checks

Run the focused tests with `NFS_MW_ROOT` set to the local installation.

```powershell
cargo test -p rockport-runtime --lib -- drive::police_special:: drive::police_block:: police_coordination::tests::meridian --include-ignored --test-threads=1
```

The installed fixture starts on lane 10068 at 65 km/h with a controlled
dispatch report. In the Heat 4 check, the two SUVs advanced 17.57 m and
16.65 m along the opposing axis in 1.5 seconds and finished on the ground.
The check then assigns full damage, turns the camera away, allows the director
to retire both units and verifies another pair can enter on the same route
after 53 simulated seconds. This checks deployment and recycling. It does
not measure how often the player encounters a wave during a normal drive.
