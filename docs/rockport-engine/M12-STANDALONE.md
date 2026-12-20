# M12 · Rockport standalone player

Open **[Run Rockport Game.cmd](../../Run%20Rockport%20Game.cmd)** on Windows. It builds the release binary with the locked offline dependencies, finds the local decoders and launches the game. For a direct launch, use `target/release/rockport-game.exe`. The executable has the Windows GUI subsystem and its own title screen. **Run Rockport Editor.cmd** remains the development application.

This build uses the existing PC data installation and the checkout's environment assets. Point `NFS_MW_ROOT` at the installation or pass `--game-root` to the executable. The fallback on this machine is `C:\NFS MW 2005`. The game reads the installed car, world, race, story, language and character data. None of these files are packaged into an installer. See [media requirements](M11-MEDIA.md) for FFmpeg and vgmstream. A missing decoder affects the corresponding movies or phone audio. Startup failures write `rockport-game.log`.

## Playing

1. Choose **New Career**, enter a name and press Enter or choose OK. The prologue starts after profile creation. **Continue Career** lists saved profiles, most recently modified first. **Challenge Series** uses a profile. **Quick Race** can use the BMW loaner and never credits career rewards.
2. The safe house and pause menu share Play, Garage, Blacklist and Progression. Select a race or milestone from the current rank, or enter free roam and open the map. The current rival's profile shows the remaining prerequisites. Win the showdown and confirm each of two reward markers where offered.
3. Browse a car or component to see it on the live model. Confirm a purchase to save it. The help strip explains unavailable items, prices and rank locks. A changed vehicle configuration ends the paused free-roam session so the next drive loads matching physics, appearance and audio.
4. Press Escape or Start to pause. Resume restores the same simulation. Returning to the safe house, abandoning an event or closing the game drops the unfinished attempt. The career saves completed transactions. It has no mid-race restore.

| Input | Keyboard | Mouse | Windows gamepad |
| --- | --- | --- | --- |
| Move and choose | Arrows or WASD, Enter or Space | Hover and click | D-pad or left stick, A |
| Go back | Escape | Right click | B |
| Change sections, filters or list pages | Q / E | Click tabs, wheel through lists | LB / RB |
| Open map in free roam | M | Play → World Map | Pause → Play → World Map |
| Pan and zoom map | WASD, plus and minus | Drag and scroll | Select to bring a destination into view, left and right to zoom |
| Set or clear a route | M on map | Click the waypoint prompt | Start on map |

See [settings and driving controls](M12-SETTINGS.md) for remapping, audio channels, camera options and language coverage.

## Integration and dependencies

The [game host](../../crates/rockport-game/src/host.rs) owns the window, graphics device, UI and live session. The [page stack](../../crates/rockport-game/src/main.rs) keeps the previous focus and uses explicit confirmation prompts. [Menu rows](../../crates/rockport-game/src/menu.rs) supply actions, gates, previews and descriptions for all input devices. The editor shares the runtime and [media crate](../../crates/rockport-media/src/lib.rs). It has its own window and document lifecycle.

| Existing system | Player connection and checks |
| --- | --- |
| M1–M6 vehicle, world and presentation | The same asset assemblers, wgpu renderer, physics, cameras and collision sectors supply the drive. The studio uses separate preview meshes so browsing a rival cannot replace the paused car. A single worker keeps the latest request and at most three recently assembled scenes. |
| M7 navigation, streaming and traffic | The [map](../../crates/rockport-game/src/atlas.rs) uses MINI_MAP.BIN, the installed world transform, race gates, site and objective positions and actual closure barriers. Selecting a waypoint uses the live career route solver and minimap. Red bars mark closures and dim markers identify locked destinations. |
| M8 pursuit | The trial is attached before polling traffic. Both the CPU stream and GPU residency must report ready before the simulation starts. This fixed a reproducible fall through a missing start road on the first pursuit objective. The M8 director owns Heat, escalation, scanner, cooldown and escape. |
| M9 races | All races launch from career trial documents through the existing race director. Exhibition events use the same settings, gates, rivals and physics. A first-place finish under pursuit removes the completed race overlay while the player escapes. |
| M10 garage | The [garage](../../crates/rockport-game/src/garage.rs) uses installed compatible parts, prices, unlock conditions and backroom rewards. Paint, vinyls, kits, wheels, spoilers, hoods, roof scoops and gauge faces depend on the selected model. Final-drive tuning changes the drivetrain and preserves the earlier checksum format at the factory setting. |
| M11 career | The same Book, Profile, Slot, Trial and reward transactions drive progression, messages and results. Saves use revision checks and file locking under `.rockport/profiles`. Set `ROCKPORT_PROFILE_DIR` to isolate a run. Settings use `.rockport/settings.json` by default. Failed settlements offer retry and confirm before discarding. |

The loading display follows preparation, GPU scene upload and streaming readiness. Stages do not predict remaining seconds. Changing menu pages keeps the showroom alive. Music fades for loading and films. Pausing clears driving input, suppresses vibration, pauses vehicle audio and stops simulation time. Restarting an event constructs a fresh attempt.

## Visual comparison

| Supplied screenshots | Implementation and capture |
| --- | --- |
| 1–4 | [Play](../../target/m12-capture/pause.png) and [opposite focus](../../target/m12-capture/opposite.png) use a compact top strip, two columns, white focus, a side-on car and a print behind the car. Lower-row focus uses the shorter area below the title. The four existing industrial prints are shared across actions by section. |
| 5–6 | [Progression](../../target/m12-capture/progression.png) uses the frontal composition, with the active artwork illuminating the scene. The other tabs use separate camera paths. |
| 7 | [Title screen](../../target/m12-capture/main.png) places the live vehicle between geometric light bars. Four primary and three secondary choices fit the requested seven actions. |
| 8–9 | [Game](../../target/m12-capture/game.png) and [audio](../../target/m12-capture/audio.png) move the camera right of the rows. A translucent description strip sits above the smaller car and its reflected image. |

The [studio renderer](M12.1-STUDIO.md) draws the car in a separate reflected pass with analytic lights and contact shading. The UI uses a 1280 × 720 reference area, scalable lettering, matching pointer targets and mip levels for the smaller headings. The driving HUD retains the existing race and pursuit instruments, with contextual goals, route distance, site entry and result presentation layered around them.

## Reproducing the checks

Run these commands from the checkout with `NFS_MW_ROOT` set. The installation-dependent suites run separately because the default workspace run skips them.

```powershell
cargo build --release --offline --locked -p rockport-game
cargo test --offline --locked --workspace --lib --bins --no-fail-fast
cargo test --offline --locked -p rockport-game --bin rockport-game -- --include-ignored --test-threads=1
cargo test --offline --locked -p rockport-media --lib -- --include-ignored --test-threads=1
cargo test --offline --locked -p rockport-runtime --lib -- installed_multi_chase_settlement installed_speedtrap_finish_in_pursuit installed_incidents_and_rewards installed_full_progression --ignored --test-threads=1
cargo test --offline --locked -p rockport-runtime --lib -- installed_drive_intro installed_pursuit_launches --ignored --nocapture
cargo build --offline --locked -p rockport-game
.\tools\m12-capture.ps1 -Name run1 -Video
.\tools\m12-capture.ps1 -Name run2 -Camera -Video
.\tools\m12-capture.ps1 -Name run3 -Cycles 500
```

The [recording script](../../tools/m12-capture.ps1) requires a fresh folder name. Use `ROCKPORT_FFMPEG` or an FFmpeg executable on PATH with libx264 or NVENC. Omit `-Video` for stills only. A video run also writes temporary uncompressed RGBA data, about 4.2 GB for the longer tour. The capture driver exists only in debug builds. It uses new profile directories, an invisible window, the actual renderer, a fixed sample interval, and the same page actions and simulation as the player. It skips films and omits most loading waits. Captures have no audio.

### Recorded evidence

* The [opening drive and pursuit checks](../../target/m12-drive-test.log) ran ordinary fixed steps with the existing test pilot. The pilot lost the first 3,119 m race and the profile correctly stayed at Intro(0). The first pursuit objective, challenges 2 and 70 and the final pursuit all reached active chases. A [separate sprint](../../target/m12-sprint-test.log) starting at `ROCKPORT_TEST_INTRO=1` finished first in 112.03 seconds over 4,203.2 m and advanced to Intro(2). These two race tests exercise both result branches from separate starting states.
* The [workspace log](../../target/m12-regression-final.log) reports 707 passed, zero failures and 199 ignored in the default library and binary suites. Separate [installed player and media runs](../../target/m12-acceptance.log) passed 13 and 14 tests respectively. The [four targeted runtime tests](../../target/m12-settlement.log) passed. They cover career progression, rewards, independent escapes within one race, and driver control during a chase while speedtrap scores are pending. The speedtrap regression injects a finish state and then runs the normal director and vehicle steps.
* The [35.75-second milestone video](../../target/m12-milestone/rockport-tour.mp4) starts with a fresh rank 15 test profile. The automated driver follows live minimap dots using throttle and steering. The [approach](../../target/m12-milestone/approach.png) leads to a [successful 130 km/h camera objective](../../target/m12-milestone/result.png). The car reached 146 km/h at the result checkpoint with a peak of 147 km/h. The test reopens the saved profile and verifies the milestone and 4,000 bounty before returning to the [updated requirements](../../target/m12-milestone/banked.png). The driver samples at 60 Hz, suspending its simulation clock while waiting for streamed sectors.
* The [500-cycle test](../../target/m12-cycles/tour.log) alternates driving, pausing, changing settings tabs and visiting all four hub tabs. Each cycle permits six simulation ticks. The clock advanced from 846 to 3,846 with no unexpected ticks across 5,000 frames. [Process and GPU samples](../../target/m12-cycles/samples.csv) show roughly 1,081–1,095 MiB of working set and 1,821–1,825 MiB of adapter memory during the rapid transitions. This test used a single active race and finished in under half a minute.
* [56.7-second tour](../../target/m12-capture/rockport-tour.mp4) and [checkpoint log](../../target/m12-capture/tour.log) cover a new profile, settings, the prologue grid and race, pause tabs, resume, the safe house, map, rival, dealer, paint, free roam, a route, a pursuit, rewards, challenges and a Quick Race start. The simulation stays at tick 846 through all the pause captures and resumes to tick 1032. The run switches to separate M11 fixtures for the open rank and reward screen.
* [Race](../../target/m12-capture/race.png), [pursuit](../../target/m12-capture/pursuit.png), [paint preview](../../target/m12-capture/custom.png), [map](../../target/m12-capture/map.png), [rival](../../target/m12-capture/rival.png) and [reward confirmation](../../target/m12-capture/confirm.png) show the 1280 × 720 composition. The tour also renders [1024 × 768](../../target/m12-capture/narrow.png) and [1680 × 720](../../target/m12-capture/wide.png). Captures live under `target` and can be regenerated after a clean.
* The [45 samples](../../target/m12-capture/samples.csv) from the debug tour show a peak process working set of 1,392 MiB and peak private memory of 2,900 MiB. CPU time reached 64.78 processor seconds over 56.02 wall seconds. The RTX 5060 Laptop GPU used Vulkan. Adapter-wide peaks reached 47% utilization and 1,583 MiB of memory in use. Other processes share the adapter. These numbers include capture overhead and do not measure release frame rate or establish long-term stability.

## Remaining validation and limitations

* The navigation test creates a profile, prepares the installed intro, checks 12 pause cycles and three layouts, drives the menu through reward confirmations across the ranks, then drops and reopens the host. It simulates prerequisite wins and story outcomes. The garage sweep covers the installed GTI variants and ten gauge faces. The full campaign, every event and every combination of purchases have yet to be played through by hand.
* Computer Use could not open the release application. The tests cover internal commands, hit targets and controller samples. Windows input delivery, focus and hot-plug behavior, physical vibration, monitor switching and long-session audio and graphics resource use still need a hardware pass.
* The [standalone garage](GARAGE.md) now includes sales, seven performance packages, Junkman markers and seven tuning sliders alongside final drive. The driving HUD displays the live nitrous reservoir. [EA Trax and the pursuit score](MUSIC.md) use the original installation. In driving, the existing vehicle, street, effects, dialogue and scanner mix remains in use.
* The [M9 race matrix](M9-MATRIX.md), [M11 career](M11-CAREER.md), [media](M11-MEDIA.md) and [language coverage](M12-SETTINGS.md) describe inherited fidelity, localization and recovery limits. This milestone does not establish full parity, a soak-test result or readiness for M13.

