# Free-roam pursuit career

Each free-roam vehicle keeps its Heat, arrest strikes and remaining impound
time. The driver shares money, total bounty and seven one-time objectives
across vehicles. A new account starts with $5,000.

## During a pursuit

Each of eight infractions counts once. A witnessed speeding start at 110 km/h
issues a speeding ticket. During pursuits a speed over 67, 80.5 or 89.4 m/s
can add speeding, excessive speeding or reckless driving respectively.
Entering cooldown adds resisting arrest. Other tickets cover police contact,
hit and run, damaged property and driving on the sidewalk. Losing sight pauses
driving checks and survival rewards. Elapsed time includes cooldown.

| Event | Bounty | Cost to State |
| --- | ---: | ---: |
| Ten seconds in sight | Current Heat row value | 0 |
| Police contact | 0 | $500 |
| Traffic contact | 0 | $2,000 |
| Hit a destructible object | 0 | Installed value, $100 fallback |
| Trigger a pursuit breaker | 0 | Large metal support value, $2,000 fallback |
| Disable a police vehicle | Current Heat row value | $5,000 × Heat |
| Dodge a roadblock | 250, or 500 with spikes | 0 |
| Escape | 100 × Heat | 0 |

Repeated impulses less than 0.75 seconds apart count as a single incident
per vehicle category. Each prop body contributes once per pursuit. The
ledger counts newly disabled cars when damage reaches the limit. Returning a
distant vehicle to the streaming pool earns no reward.

## Outcomes

Escape banks the bounty and pays $250 plus one tenth of that bounty. Each
new objective adds $1,000. Objectives can overlap and require an escape.
The seven targets are 60 seconds, four infractions, two roadblocks dodged,
two disabled cars, Heat 3, $15,000 damage and 25,000 bounty. The summary
lasts 12 seconds or until the next pursuit.

An arrest or wreck forfeits the current bounty, returns the car to Heat 1
and adds one strike. The fine is $150 per Heat level, $100 per distinct
ticket and one percent of the damage bill. Debt is allowed. At three strikes
the car is impounded. Wait 30 seconds of simulation time for free release
or press **E** (shift up) to pay $1,000 immediately if funds allow.
Release clears the strikes. Resetting the drive during a pursuit preserves
Heat and awards nothing. Resetting during impound preserves the hold.

## Local saves

Interactive free roam stores progress in `.rockport/pursuit-career.json`
relative to the working directory. Set `ROCKPORT_CAREER_PATH` to use a
different file. The save uses vehicle model names as keys. Changes are
written through a temporary file at the outcome, on release, and on reset
or normal closure during a pursuit or hold. An unreadable or unsupported
file stays intact and the session falls back to memory. Diagnostics can
use the same rules in memory. Run one interactive session per save file.

## Evidence and tuning

The local PC build's `GLOBAL/attributes.bin` has SHA-256
`3d0362f2c052b2f93576852f504cb7806b14eefbf83b8531d45dc1d430ec6337`.
The following observations use its VPAK relocation table, the repository's
VLT hash and matching A-section names.

* Class `0xe4c3d904` contains the named records `speeding_ticket`,
  `reckless_ticket`, `fleeing_ticket`, `damage_property_ticket`,
  `hit_and_run_ticket`, `driving_sidewalk_ticket` and `racing_ticket`.
  Other records include `total_infractions`, `pursuit_length`,
  `cops_destroyed_in_pursuit`, `bounty_in_pursuit`,
  `cost_to_state_in_pursuit`, `roadblocks_dodged` and `tire_spikes_dodged`.
  The free-roam rules use a separate police-contact ticket. No race event
  system is attached. Sidewalk checks sample the car position against
  resident terrain triangles with sidewalk material names, above 3 m/s
  within one metre of the surface, at most eight times a second.
* The local `GLOBAL/gameplay.bin` contains milestone names for duration,
  damage, infractions, units disabled, roadblocks and spikes, plus impound
  release and additional strike capacity rewards. These names identify
  categories only. They do not establish conditions or prices.
* Ghidra shows `0x4299b0` reporting property bit `0x20` to `0x5fdda0`,
  which merges a bitset and publishes its population count as total
  infractions. A new bit calls `0x624770`. See the [recovered branches](PURSUIT-EXTENSIONS.md)
  for the other bits. At `0x6013f0` Cost to State comes from offset
  `+0xe0`. Bounty combines `+0x44` and `+0x40` on a different object.
* The [prop reader](../../crates/rockport-assets/src/props.rs) resolves
  inherited field `0x6db7d192` on class `0xce70d7db`. Observed values
  include 100 for the default, 25 for a cone, 75 for a payphone, 200 for
  glass and 3,000 for a gas station roof. Both `0x4163f0` and `0x4299b0`
  pass nonzero values to an event via `+0x18`. A second vehicle branch
  uses 2,000. Applying that amount to traffic contact is provisional.
* The [Heat reader](../../crates/rockport-assets/src/pursuit_profiles.rs)
  reads class `0x551e22b3`, layout `+0x88`, field `0x1e2a1051`. Values
  for Heat 1 through 7 are 100, 500, 1,000, 5,000, 25,000, 30,000 and
  30,000. The ten-second award follows the observed time bucket and tier
  load. Using this value again on unit disable is a gameplay choice.

The observation thresholds, contact filters, scoring formulas, challenges,
financial consequences, impound duration and save format are Rockport
tuning. No original career saves are read or written.

## Verification

Run `cargo test --offline -p rockport-runtime --lib pursuit_career`.
With `NFS_MW_ROOT` set, this checks installed prop values in addition to
synthetic incident, reward, impound and save tests.
