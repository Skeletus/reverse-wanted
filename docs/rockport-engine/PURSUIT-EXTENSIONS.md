# Free-roam police and pursuit mechanics

Start **Run Rockport Free Roam.cmd** with `NFS_MW_ROOT` pointing to the local
PC installation. Interactive free roam uses a separate Rockport save.
The editor preview and diagnostic fixtures keep their progress in memory.

| During play | What to look for |
| --- | --- |
| Find a patrol | A witnessed collision, sustained speeding or contact with a cruiser can start a pursuit. |
| Watch the center gauge | Arrest pressure fills toward Busted. Losing sight fills toward Evade. The damaged, active and disabled police counts sit above it. Backup time appears underneath. |
| Check the counters | Recent infractions appear at the upper left. The clock, bounty and milestones occupy the upper right. Hazard, damage and cost readouts sit above the tachometer. |
| Hit a red triangle | Strike the marked structure at 6 m/s or faster. Its collapse can disable pursuing units. A slow-motion camera shot blends back to driving. |
| Break contact | The bar changes to cooldown. Stop at a pale blue hiding marker for faster progress or enter a green house marker slowly to end the pursuit. A new sighting cancels the hiding bonus. |
| Finish a pursuit | Escape banks bounty. A bust or wreck costs cash and adds a strike. At three strikes, wait 30 seconds or press E to pay for early release. |

[Heat and reinforcements](PURSUIT-HEAT.md) · [SUV waves and Meridian](PURSUIT-DEPLOYMENTS.md) ·
[Locations](PURSUIT-SITES.md) · [Scoring, milestones and saves](PURSUIT-CAREER.md)

## Driving HUD and results

The [pursuit instruments](../../crates/nfsmw-render/src/hud/pursuit/live.rs)
use the installed [HUD_SingleRace package](PURSUIT-HUD-SOURCES.md), textures,
English labels and font. Nearby patrols drive a directional radar outside a
chase. During a pursuit the ticket panel can display four recent infractions.
The clock pauses on cooldown, the blue bar tracks search progress and the
hiding icon appears while the bonus applies. The driver supplies all readings.
Testing Grounds omits career scores. A scripted pursuit of a civilian leaves
the player's pursuit gauge off.

Scanner captions, hazard text and the rotating progress readings use the
local simulation. The four milestone slots show time, damage to property,
roadblocks and spike strips. The remaining count reflects all seven career goals.

The result stays up for 12 seconds. Below 3 m/s, an escape opens the installed
`PostRace_Pursuit.fng` summary with the local reward and garage totals.
After an arrest, `BUSTED_OVERLAY.fng` shows the police camera for 1.6 seconds
before the fine and strikes appear. Driving faster leaves a compact summary
above the road. A third strike goes straight to the impound countdown,
which persists after the summary closes. E appears when the garage can
cover the early-release fee.

## Scanner and feedback

[Dispatch](../../crates/rockport-runtime/src/scanner.rs) follows contact,
response, escalation, aircraft, SUV deployment, Meridian, roadblocks, spikes,
breakers, disabled units, search, reacquisition and outcomes. A hazard or
state change interrupts the current call. A single pending message prevents
backlogs. Local captions work with audio disabled. The game's audio renderer
mixes the mono signal into the vehicle output, including pause, reset and
master volume. The 15 original prompts were synthesized offline with the
installed Windows voice. Rebuild them with [render-scanner.ps1](../../tools/render-scanner.ps1).
The game needs no speech service at runtime.

The project uses an original officer, Meridian, and original radio prompts.
The installed map, vehicles, breaker structures and World Moment camera
tracks load at runtime. There is no original career file import or scripted
story progression. The seven challenges belong to this free-roam career.

## Evidence from this pass

REA opened the x86 PC executable with Ghidra 12.2. Its SHA-256 was
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
The local export is `target/rea-pursuit-extensions.json`. The addresses
below refer to that build. Searches, xrefs, Ghidra decompilation, PE reads
and the local VPAK and track readers were used together.

| Observation | Implementation and uncertainty |
| --- | --- |
| The speed branch at `0x6f21c8..0x6f223d` compares one return value against 67, 89.4 and 80.5. Wrappers `0x6e9890`, `0x6e9860` and `0x6e9830` pass bits 2, 4 and 1 to `0x5fdda0`. | Use absolute speed in m/s and strict thresholds. Units and ticket names are inferred. The 110 km/h ambient contact rule is separate. |
| The new-bit branch of `0x5fdda0` calls `0x624770` and publishes a population count. Collision code at `0x4299b0` supplies bits 8, 16 and 32. The cooldown transition at `0x4449a4` supplies 64. A road check in `0x42f140` supplies 128 after `0x76fe90`. | Count each type once. Map vehicle contacts, resisting arrest and sidewalk driving by context. The terrain-name test is an approximation of the road check. |
| `0x4163f0` and `0x4299b0` read prop key `0x6db7d192`. The stats publisher at `0x6013f0` reports damage and adds two bounty counters. | Read installed prop costs. The vehicle amounts, penalties, rewards and objective requirements are local decisions. |
| The seeded Ghidra listing at `0x443cdb` publishes pursuit length. On tier change `0x443e21` loads the profile's +0x88 into +0x174. At `0x44450d..0x44453f` the old and new clocks are scaled by 0.1, converted to integers and compared. Crossing the boundary passes +0x174 to a virtual call. | Pay the tier value per ten visible seconds. Mapping this virtual call to bounty and using visibility as the gate are inferred. |
| In the same listing `0x44484f` looks up `0x7fcee250` and accumulates the rate times elapsed into +0x164. The fallback constant at `0x890604` is 3. The installed values are 4, 5, 6, 7, 8, 8, 8. | Add the installed bonus to normal cooldown while hidden, giving 5× through 9× total progress. Separate bonus time resets on sight. |
| `0x7273c0` and `0x722db0` load region records. `0x5ef640` turns type 8 into map class 11. `0x701190` groups the patrol SUV key with the other SUV keys. | Use installed polygons, seven Heat rows and the actual SUV patrol handling record. The original event restrictions and placement cadence remain unverified. |
| REA found the speech-flow groups for roadblocks, observers, strategy and pursuit plus events for suspect movement and loss of contact. | These identify broad event categories. Dispatch scheduling, captions, timing and priority use local logic. |

REA did not resolve the main pursuit entry reliably in this session. For
the clock and shelter reads I checked the explicit same-hash Ghidra listing
in `target/heat-study/seeds/00443ba0.txt`, reproducible with the
[seed workflow](POLICE-AI-NATIVE.md#reproduce). The PE constants and profile
fields were read from the installation. None of these static observations
establish frame-by-frame equivalence.

## Verification

```powershell
cargo check --offline --workspace --all-targets
cargo test --offline -p nfsmw-formats -p nfsmw-render -p rockport-assets -p rockport-world -p rockport-runtime --lib
cargo test --offline -p rockport-assets --lib installed_pursuit -- --ignored
cargo test --offline -p nfsmw-formats --lib feng -- --include-ignored
cargo test --offline -p nfsmw-render --lib hud::pursuit -- --include-ignored
cargo test --offline -p rockport-runtime --lib -- --ignored installed_ambient_police installed_heat_clock installed_director_stages hud_assets pursuit_sites police_special police_block police_air installed_tactical --test-threads=1
cargo run --offline -p rockport-runtime --example pursuit_career
cargo run --offline -p rockport-runtime --example pursuit_hud
cargo run --offline -p rockport-runtime --example pursuit_hud -- 1024 768
```

The `pursuit_career` example uses an in-memory career and writes five frames to
`target/pursuit-career`. It selects a diagnostic approach behind a real
ambient patrol, resolves a collision and captures the chase, rising arrest
pressure, the police camera and the final result. It does
not read or modify the interactive save. It checks the Rust game only.

The `pursuit_hud` example renders synthetic readings on a single street to
exercise rare cases such as all eight tickets and a third strike. The default
1280 × 720 captures go in `target/pursuit-hud`. Explicit sizes get separate
subdirectories such as `target/pursuit-hud/1024x768`.
