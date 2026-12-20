# M11 · Rockport career

## Play and test

Open [Run Rockport Career.cmd](../../Run%20Rockport%20Career.cmd) in a checkout with the Rust dependencies cached. The launcher reads the supplied PC game directory from `NFS_MW_ROOT` or `NFSMW_GAME_ROOT`. It discovers the local FFmpeg and vgmstream executables described in [Media setup](M11-MEDIA.md). Standalone Cargo runs need those programs on PATH or the two decoder variables set. The sources ship no original assets, native saves or decoders.

- Create a profile with 1–24 ASCII letters, digits, underscores or dashes to start the opening sequence. Reopening a slot continues from the last committed event or choice. Escape skips a movie.
- **Story** shows the next drive, rank requirements, races and pursuit targets. After the fifth opening event, spend the three earned prizes at the dealer. **Garage** offers upgrades, car selection, impound recovery and backroom items.
- **Safe house** lists available locations and unlocked events. Start free roam here. Approach an unlocked site below 15 km/h outside a pursuit to enter it. Escapes and qualifying camera passes commit checkpoints in free roam. Launching a specific objective ends that attempt at resolution. **Inbox** replays received messages. **Challenges** uses loaners and its own completion list.
- The editor retains its driving controls, camera toggle, graphics and audio settings. Automatic gears are optional. Drag requires manual shifts with Q and E. Return to career abandons an unfinished attempt. Saves capture completed transactions, without ongoing physics state.

For developer sessions choose **Career Testing Grounds** in the editor, use the profile screen, or run `"Run Rockport Career.cmd" --career-grounds`. **Testing** selects any opening event, the dealer, any rival, the escape or the completed chapter. The inspector shows requirements, opponents, barriers, rewards and upgrades. The showdown buttons prepare the prerequisites and start the selected race. The trigger list links to the associated drives. The media archive previews installed movies, calls, messages and credits.

Advance, win/loss, arrest, locked challenge and full progression controls operate on an in-memory profile. Garage and reward actions use ordinary transaction code. The save test writes to a private temporary directory. Loading a real slot disables simulation actions. Play sessions leave the editor document intact.

## Dependency audit

| Prior work | Integration |
| --- | --- |
| [M8 pursuits](PURSUIT-CAREER.md) | Reuse dispatch, reserve units, damage, cooldown, bust, roadblocks, breakers, traffic, fines and Heat. Feed the measured incident to the active profile. Suppress the independent free-roam wallet and generic goals during campaign sessions. A chase can continue after the race. |
| [M9 races](M9-RACING.md) | Reuse routes, grids, per-opponent skill, catch-up, traffic, police, six race modes and placement. The temporary race document adds the chosen player and installed opponent presets. The driver uses M9 Normal tuning. See [AI limitations](M9-DRIVERS.md). |
| [M10 vehicle audit](M11-VEHICLES.md) | The checkout had racer and police builders, the BMW viewer and an M8 garage ledger. A general dealer, performance installer and player garage were missing. The new asset tables and selection adapter use the existing vehicle loaders. |
| Editor and runtime | A transient Play document attaches a career observer after the existing fixed step. Physics, streaming, recovery, environment, destruction, mixer and both chase cameras stay on existing paths. |

[Book and Profile](../../crates/rockport-runtime/src/career/mod.rs) separate installed data from mutable state. [Trial](../../crates/rockport-runtime/src/career/trial.rs) resolves activities to a vehicle, world configuration and objectives, then observes M8 and M9 at 120 Hz. [Settlement](../../crates/rockport-runtime/src/career/results.rs) checks the launch against the active profile and produces a candidate. The [editor](../../crates/rockport-editor/src/career_ui.rs) saves it before replacing the current profile or queuing a narrative transition. Developer fixtures inject outcomes for simulation only.

### M11.1 · Profiles

[Slot](../../crates/rockport-runtime/src/career/save.rs) uses `.rockport/profiles/profile-<name>.json` or `ROCKPORT_PROFILE_DIR`. Version 1 stores a monotonic revision and SHA-256 over version, revision and canonical typed state. The checksum detects corruption. Writers take an exclusive lock, check the previous checksum, sync a new same-directory file and rename it into place. Unix also receives a best-effort parent directory sync. Unsupported versions, damaged files and conflicts are rejected. The result screen can retry a failed write. The original game saves and M8 ledger stay separate. Native save import remains unresolved.

The slot includes the stage, active bin, cash, totals, active car, presets, upgrades, visuals, strikes, heat, completed races and objectives, reward inventory, picks, shuffle seed, challenge access and results and message read flags. Availability is derived from those records and the installed tables.

### M11.2–M11.6 · Story, economy and world access

See [installed data](M11-DATA.md) for field keys, relationships and counts. The opening preset is `M3GTRCAREERSTART`. The ordered events are `16_1_0_partial_dday`, `16_2_2_sprint`, `16_2_3_sprint`, `16_1_1_circuit` and `16_2_1_d_day_intro`. The middle three each pay $10,000. The final race crosses the engine-failure trigger, removes the BMW and advances to the dealer. A zero initial wallet yields $30,000 at the first purchase. First-win-only payouts and the initial wallet are Rockport decisions. Vehicle and part prices come from the frontend database.

Each bin references its races, objectives, region barriers, Heat ceiling and unlocks. Dealers, shops and safe houses have individual gates. The 512×512 portraits use `GLOBAL/RIVALS.BIN` entries `RIVAL_01` through `RIVAL_15`. The names, strengths and biographies come from the English language table. The editor supplies its own menu layout.

| Rank | Rival | Distinct wins | Milestones | Career bounty |
| ---: | --- | ---: | ---: | ---: |
| 15 | Sonny | 3 | 3 | 20,000 |
| 14 | Taz | 4 | 3 | 50,000 |
| 13 | Vic | 4 | 3 | 100,000 |
| 12 | Izzy | 4 | 3 | 180,000 |
| 11 | Big Lou | 5 | 3 | 300,000 |
| 10 | Baron | 5 | 4 | 500,000 |
| 9 | Earl | 5 | 4 | 790,000 |
| 8 | Jewels | 5 | 4 | 1,180,000 |
| 7 | Kaze | 7 | 4 | 1,680,000 |
| 6 | Ming | 7 | 4 | 2,300,000 |
| 5 | Webster | 7 | 4 | 3,050,000 |
| 4 | JV | 7 | 5 | 4,050,000 |
| 3 | Ronnie | 8 | 5 | 5,550,000 |
| 2 | Bull | 8 | 5 | 7,550,000 |
| 1 | Razor | 9 | 5 | 10,000,000 |

### M11.7–M11.10 · Pursuits, showdowns and markers

M8 reports chase duration, peak Heat, damaged units, bounty, infractions, roadblocks, spikes and cost to state. Escapes credit the measured pursuit bounty and one-time installed awards. Duration uses a minimum, fast evasion a strict upper bound, and cameras check the swept vehicle segment and speed in km/h. M8 scoring mixes recovered values with tuned contact, damage and escape awards. The complete original scoring formula remains unresolved.

All 37 showdown races follow the ordered bin lists. Each success persists the series index. A loss restarts the series. Ranks 15 through 2 each award two distinct picks from six markers. Three parts are visible and three rewards hidden. The shuffle is seeded per profile and rank. Cash, a pink slip with the installed preset, jail and release passes, strike capacity and compatible parts affect later play. A performance reward fits the highest supported installed package. Original unique performance modifiers and the native RNG remain unresolved.

### M11.11–M11.13 · Story, communications and safe houses

See [media evidence](M11-MEDIA.md) for playback, captions, ending, credits, SMS and phone bank. Event transitions, two prologue call gates and the final pursuit feed the queue. English movie tracks and Spanish voice recordings come from this installation. Timing, clip order in several transitions and actor synchronization are partly inferred. The absent epilogue movie and other real-time scenes remain gaps. The safe house and garage share the profile and event graph used by Story.

### M11.14–M11.16 · Arrests, escape and challenges

Arrests and wrecks use the M8 fine and an initial three-strike allowance. A jail pass absorbs a penalty. An unpaid fine triggers a hold. Another available vehicle becomes active. A release pass or the M8 $1,000 fee can recover an impounded car. With no available car or affordable release the career fails. Last-car recovery, automatic pass spending and failure policy are adaptations.

After Razor's five races the recovered BMW starts the Heat 6 pursuit. Normal cooldown cannot end the chase. After 300 seconds the road opens and the bridge call plays. The navigation graph supplies approach directions. Crossing the win plane in the escape direction triggers the ending. The lower loss plane fails the attempt. The installed pursuit pays $200,000. The original timer, police timing and precise failure volume remain unresolved. See [bridge tests](M11-DATA.md) and [ending motion](M11-MEDIA.md).

The 70 challenges use 35 races and 35 pursuit definitions with preset cars. The first two open the normal series. The links reach 68. Challenge 69 requires the installed event code. Challenge 70 is marked open in the supplied Black Edition data. The sponsor reward grants one compatible performance upgrade per family in this implementation. Bonus car conditions use installed hints and corresponding event or completion state. Bonus quick races leave career money and vehicle ownership unchanged.

## Original executable evidence

The local PC `speed.exe` SHA-256 was `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. I examined it with REA's Ghidra provider and separate Ghidra 12.2 headless runs using [M5Focused.java](../../tools/M5Focused.java). Local outputs are under `target/m11-gh`, `target/m11-gh2`, `target/m11-gh3` and `target/m11-rea-evidence.json`. The REA session was closed, saved and reset. The addresses below refer to this build. Evidence IDs are abbreviated.

| Addresses | Static observation | REA evidence |
| --- | --- | --- |
| `0x5ee250` | Reads activity stat `704f72e8`, bin `6ce23062` and target `8445af47`. The latter two land at +0xa and +0xc. | `ev_309af268c8a4` |
| `0x5fb920`, `0x611ba5` | Resolves cash float `d8baa07b` or override. Caller converts and adds to +0xb4. The replay policy is unknown. | `ev_309af268c8a4` |
| `0x57f4d0`, `0x50e260`, `0x549150`, `0x531cf0` | SMS lookup includes unsigned byte IDs formatted into message keys. | `ev_309af268c8a4` and focused exports |
| `0x61e750`, `0x612220`, `0x605170` | Registration includes AwardPlayerBounty, GetPlayerBounty, IsRaceUnlocked, UnlockRace, AwardCash and EnableBinBarriers. The race unlock routine sets flag 8. | `ev_a5d51a78756b`, `ev_db87a5d7a1f1` |
| `0x7a34f0`, `0x7a3c00` | Impound UI states and four preset hash comparisons resolving to bonus hint keys `bd8bac91` through `bd8bac94`. | `ev_a5d51a78756b`, `ev_db87a5d7a1f1` |
| `0x8f8520`, `0x652f70` | Sponsor event code and registration of a two-entry table. | `ev_abcf8bfba51e` and focused exports |
| `0x5435d0`, `0x526a20`, `0x518c50`, `0x518df0` | Profile and NFSMWSD references, autosave icon and overlay states including SAVE_DONE and SHOW_INCOMING. This evidence does not identify the full serialized layout. | `ev_3f7b6e25d02a`, `ev_421695d32a06`, `ev_a5d51a78756b` |

## M11.17 · Validation and remaining risks

The following results were measured on the supplied installation. The campaign graph, car launches, media tests and race drives establish different things.

| Test | Observed result | Coverage limit |
| --- | --- | --- |
| Workspace | 710 passed, 0 failed, 243 ignored across the default test targets | Installed-data tests require separate runs. |
| [Career tests](../../crates/rockport-runtime/src/career/tests.rs) | All five installed tests passed in their default configuration. The simulation reached credits through 187 save/reload transitions, including all 15 rivals, 37 showdown races and 14 reward pairs. It then reached all 70 challenges. | The simulation injects event and incident outcomes. It checks state changes and reachability. |
| Persistence and transactions | Stale writer, duplicate name, invalid version, damaged checksum, replays, insufficient funds, locked actions, strike limit, release, failure, pink slips, visual and performance purchases, fitted parts and exact thresholds checked | No power-loss injection or migration from native profiles. |
| [Data and geography](M11-DATA.md) | All 168 career race references, 145 other starts, 3,633 vehicle placements, region barriers, gate collisions and BMW jump tests passed | Terrain and admission checks are independent of winning an event. |
| [Vehicles](M11-VEHICLES.md) | 183 configurations passed, covering the 32 dealer models with factory, store and backroom choices, both BMW configurations, all challenge assignments and each rival | The [standalone garage](GARAGE.md) adds sales, working nitrous, unique performance effects and tuning. Decals and some material settings remain unresolved. |
| Pursuits | A rank 15 objective, challenges 2 and 70 and Heat 6 final pursuit launched with actual traffic, police, player motion and chase telemetry | These runs verify initial admission and Heat. They stop after the chase starts. |
| [Camera drive](../../crates/rockport-runtime/tests/career_camera.rs) | The Cobalt followed the HUD route from the installed rank 15 start. It entered the 30 m radius at 147 km/h against a 130 km/h target after 3,408 fixed ticks. The session awarded the milestone and bounty. | Two earlier test lines arrived too slowly. The successful test follows the right lane using a 30 m lookahead, with ordinary steering and throttle inputs. |
| [Media](M11-MEDIA.md) | Ten tests passed. First frames and full soundtrack durations checked for 32 movies. All 97 calls decoded. 95 messages resolved. The ending test sampled 151 frames. | Full synchronization and every native story transition remain unverified. |
| Editor | Graphical smoke loaded the lab, Sonny's portrait and race list, played the Cobalt, changed camera modes, paused, advanced 840 fixed steps, resumed and returned to an unchanged document | Programmatic input and lifecycle checks. The underlying editor view supplies the menu background. |

### Driving results

The installed drive test feeds steering, brake and throttle to the player through M9's test pilot. Each run starts from a prepared chapter. The race result, speed, route progress and trigger crossings come from the live simulation. Each row is a separate run. The test accepts an actual resolved loss as a legitimate result.

| Drive | Seconds | Distance (m) | Outcome |
| --- | ---: | ---: | --- |
| Partial D-Day | 113.65 | 3,119.0 | First, Mia call crossed |
| First sprint | 112.03 | 4,203.2 | First |
| Second sprint | 122.82 | 4,783.5 | First |
| Opening circuit | 177.87 | 6,658.1 | First |
| D-Day | 217.38 | 7,765.6 | Engine failure at 95 km/h, dealer opened |
| Sonny 1, Cobalt | 400.44 | 9,139.3 | First, second event unlocked |
| Sonny 2, Cobalt | 191.53 | 6,527.6 | First, marker selection opened |
| Razor 1, Cobalt | 292.69 | 9,666.4 | Lost, rank stayed open |
| Razor 5, Cobalt | 720 s test budget | 10,211.7 | Pilot stalled at 0 km/h, no result or advancement |
| Razor 5, Carrera GT | 381.76 | 11,769.1 | First, recovered BMW and advanced to Escape |

The original [recorded gameplay samples](../../analysis/m5/gameplay-video/overview/contact-sheet-00.jpg) show the BMW, pursuit display, safe cooldown and a return to driving after the summary at roughly 110–130 seconds. The career records a free-roam checkpoint while retaining the same running world. M8 and M9 still control the driving view and instrumentation. These samples cover free roam. No original new-profile-to-credits trace was captured. Code and carrier comparisons cannot establish equal timing, AI balance or complete campaign playability. The [previous M9 sweep](M9-MATRIX.md) also records pilot stalls and weak completion rates for drag and tollbooth. A continuous human-driven clear of every rank, all challenges and the complete bridge pursuit remains unverified.

### First showdown race at every rank

I launched the first race for each of the 15 opponents from a qualified fixture with the starter Cobalt and the ordinary M9 player pilot. Each run used its own session. The table records the initial sweep. Rows without elapsed time reached the 720 s test budget. The distance for a stalled car is the last ten-second sample.

| Rank | Installed event | Race time (s) | Distance (m) | Outcome |
| ---: | --- | ---: | ---: | --- |
| 15 | `15_1_2_circuit` | 400.44 | 9139.3 | First, advanced |
| 14 | `14_2_4_sprint` | — | 6015.2 | Stalled |
| 13 | `13_2_3_sprint` | 261.10 | 8967.7 | First, advanced |
| 12 | `12_2_1_sprint` | 180.10 | 6086.7 | First, advanced |
| 11 | `11_1_2_circuit` | 332.98 | 11085.5 | First, advanced |
| 10 | `10_2_1_sprint` | 264.59 | 8949.0 | First, advanced |
| 9 | `9_5_3_speedtrap_race` | 206.34 | 5945.6 | First, advanced |
| 8 | `8_2_1_sprint` | — | 10100.9 | Stalled |
| 7 | `7_2_2_p2p` | 290.79 | 9832.2 | First, advanced |
| 6 | `6_1_1_circuit` | — | 5866.0 | Stalled |
| 5 | `5_2_2_sprint` | 314.73 | 7883.1 | First, advanced |
| 4 | `4_5_2_speedtrap` | 229.38 | 7124.4 | First, advanced |
| 3 | `3_1_2_r_circuit` | 458.16 | 14802.6 | First, advanced |
| 2 | `3_1_1_r_circuit` | 578.07 | 19185.4 | Lost, returned to Open |
| 1 | `1_5_2_speedtraprace` | 292.69 | 9666.4 | Lost, returned to Open |

Ten races advanced, two losses returned to the open rank and three pilots stalled. The two losses produced no progression. Taz and Jewels stopped near world coordinates (2594, 251, −4187). A purchased IS300 also stalled there against Taz. Ming stopped near (934, 113, 144). A second test pilot retries slow climbs and backs away from obstacles with brake, steering and throttle inputs. This changes only the test driver.

### Recovery runs

The revised test driver follows the minimap after a slow climb and can back away under ordinary pedal control. No race pose, speed, trigger, result or production controls were changed for the retries. The Cobalt remained stuck against Taz. Attempting to buy the GTI failed for insufficient funds. The same profile could buy the Punto and complete that race. The revised pilot also lost an opening race replay at 129.49 s. The profile remained on the first event. This illustrates why an actual terminal result and a victory are counted separately.

| Opening showdown | Test vehicle | Seconds | Distance (m) | Result |
| --- | --- | ---: | ---: | --- |
| Taz | Punto | 302.78 | 7,900.8 | First, second event opened |
| Jewels | Cobalt | 448.42 | 12,840.7 | First, second event opened |
| Ming | Cobalt | 333.65 | 9,054.1 | Lost, returned to Open |

Together the initial and recovery runs produced a terminal result in the first race against every rival. Twelve have a recorded first place. Ming, Bull and Razor have a recorded opening loss. These runs used prepared chapter states. They do not verify all 37 races under live driving conditions. Files under `target/m11-grid-*`, `target/m11-map-*` and `target/m11-alt-14-1.log` preserve the local diagnostics. The final focused run including the installed career and M8 ledger tests passed all 18 checks.

### Reproduce

Set `NFS_MW_ROOT` to the supplied PC installation in PowerShell. The data, car and media reports have the additional test commands. Local logs and screenshots in `target/m11-*` are ignored by Git.

```powershell
cargo test --offline --locked --workspace --no-fail-fast
cargo test --offline --locked -p rockport-runtime --lib career::tests::installed_ -- --ignored --nocapture --test-threads=1
cargo test --offline --locked -p rockport-runtime --lib installed_bridge_run -- --ignored --nocapture
cargo test --offline --locked -p rockport-runtime --test career_camera -- --ignored --nocapture
cargo run --offline --locked -p rockport-editor -- --career-grounds --game-root "$env:NFS_MW_ROOT" --smoke-test target/m11-smoke
```

For an individual drive, the optional test variables `ROCKPORT_TEST_INTRO` (0–4), `ROCKPORT_TEST_RIVAL` (15–1), `ROCKPORT_TEST_ROUND` (one-based) and `ROCKPORT_TEST_CAR` (dealer model) select the fixture. A rival overrides the opening chapter. The car goes through the regular purchase rules. Run `cargo test --offline --locked -p rockport-runtime --lib career::tests::installed_drive_intro -- --ignored --nocapture` in that shell.
