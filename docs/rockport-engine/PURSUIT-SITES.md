# Free-roam pursuit locations

Pursuit breakers work throughout Rockport free roam, including when ambient
police are turned off in the editor. A hit plays the collapse and camera
sequence. Only pursuing units can be disabled by the collapse. A chase
that starts afterward gives no credit for the earlier hit. Spent sites
return when a pursuit ends or the player resets the drive.

Once a chase begins, the minimap shows nearby locations at their world
coordinates. The player and police markers stay above these symbols.

| Symbol | Action | Effect |
| --- | --- | --- |
| Red triangle | Hit a support, pump, base or the marker at 6 m/s (about 22 km/h) or faster. | The structure breaks apart. The icon disappears once the breaker is spent. |
| Pale blue marker | Stop inside the marked area in cooldown and stay out of sight. | Below 2 m/s the cooldown clock advances at 5×, 6×, 7×, 8× or 9× speed at Heat 1, 2, 3, 4 or 5–7 respectively. Leaving stops further bonus accrual. |
| Green house | Enter the gate in cooldown, unseen, below 5 m/s. | The pursuit ends as an escape. |

When hiding is available, nearby cyan and green signs appear in the world.
Regaining police or aircraft sight removes the shelter bonus. The same
ground and air visibility tests used by the pursuit director still apply.
The safehouse awards a normal escape without opening a garage screen.
Civilian target scenarios and authored test fleets have no active locations.

## Evidence from the installed PC data

The runtime loads locations once from the selected installation. It converts
track coordinates X, Y, Z to renderer coordinates X, Z, −Y. No city coordinate
list is embedded in the runtime.

| Resource | Evidence |
| --- | --- |
| `TRACKS/L2RA.BUN` chunk `0x80034147`, child `0x3414a` | The installed bundle contains 34 type-8 regions. Functions `0x7273c0` and `0x722db0` group the variable records by the first word and use size at +0x42. Function `0x5ef640` calls `0x727480(0,8,previous)`, reads +4, +8 and +0x14, and creates class 0xb icons via `0x5e9ec0`. The 0x14-stride icon table at `0x8f3ac0` identifies `HIDING_SPOT_%d` at `0x8f3b9c` and `PURSUIT_BREAKER_%d` at `0x8f3bb0`. The region vertex count at +0x40 and pairs from +0x44 account for each record's full size. |
| `TRACKS/L2RA.BUN` chunk `0x34146` | A 16-byte aligned table holds 48-byte markers. The 37 rows with +8 equal to `0xec90a22a` have positions at +0x10 near registered breaker structures. Examples include the gas pumps by (810,4494), support posts by (242,2679) and boat supports by (4444,44) in track axes. See [placements](../../analysis/m6.3/full-prop-coverage/raw/placements.csv) and [sequence bindings](../../analysis/m6.3/full-prop-coverage/PENDING-MODELS.md). This marker interpretation is inferred from spatial matches. The host interprets the low 16 bits at +0x20 as a turn. |
| `GLOBAL/gameplay.bin`, `gpcore` | Four records of class `0x5cea9d46` inherit from `zone_safehouse` (`0x326427bb`). Each has a relocated position field `0x9f743a0e` and scalar `0x39bf8002` of 7.0, interpreted as gate radius in metres. They are distinct from the respawn markers. |

## Breaker structures and cameras

The [catalog](../../crates/rockport-assets/src/breaker_catalog.rs) matches
37 track markers to 162 registered components in 39 disk sections. The
mapping uses marker order, model names and placement origins, checked against
the `0x34108` handles and `0x34027` collision registrations. Original meshes
are individually movable, including components in adjacent stream sections.
The installed dataset yields 682 direct fragment instances across all sites.

The [CARP reader](../../crates/rockport-runtime/src/breaker_sequence.rs)
resolves attributes in `GLOBAL/ATTRIBUTES.BIN`, event lists in
`TRACKS/L2RA.BUN` (`0x3b811`), solid hierarchies (`0x3410c`) and collision
markers (`0x3b901`). It uses release, hide, particle start/stop and physical
stimulus events. A shot name selects the matching `EPlayRaceNIS` and
`EBreakerStopCops` cue. The latter's two scalars are interpreted as the
radius in metres and duration in seconds for disabling pursuing units.

The [camera reader](../../crates/rockport-runtime/src/breaker_camera.rs)
resolves 14 `NIS/Scene_WM*_BundleB.bun` shot bindings (`0x37030`) to the
camera data in `GLOBAL/InGameB.bun` (`0x3b210`). Scene names select 36
world anchors for the 37 triggers. The two greenhouse markers share the
trailer park shot. The donut and tire shops use the same torus roof camera
at different anchors. Each shot runs for its authored 3 or 3⅓ seconds.

### REA and Ghidra findings

Addresses below refer to the PC `speed.exe` with SHA-256
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.

| Native functions | Behavior used in the reconstruction |
| --- | --- |
| `0x640f00`, `0x620df0`, `0x6f51f0` | Start the NIS, send the stop-cops message and select the world moment mode. |
| `0x4491e0`, `0x6ea390` | Select the named marker and read its origin and turn. The host matches nearby markers by distance and heading. |
| `0x47b300`, `0x47f490`, `0x482578`, `0x46d620` | Ground the endpoints, interpolate eye and target with Hermite curves and convert lens data to the view angle. |
| `0x6ef2c0`, `0x6f58d0`, `0x6ea750`, `0x6f7520` | Load the shot duration, advance the moment and return to player control. The native path includes an AI driver handoff. |

## Host gameplay decisions

The [collapse simulation](../../crates/rockport-runtime/src/pursuit_sites/breaker.rs)
uses the original releases and meshes. It estimates motion after release
from contact direction, dimensions and mass. Roofs drop, towers pivot,
boats lean and the donut and tire roll. The implementation handles direct
releases and nearby prop impulses. It does not replay every secondary CARP
transition or reproduce the native collision solver for detached pieces.

The [presentation clock](../../crates/rockport-runtime/src/pursuit_sites/moment.rs)
runs the camera at full speed. It eases simulation down to 0.42× using
whole 120 Hz steps for vehicles, debris, timers and particles. The driver
retains steering while the chase camera tracks the car in the background.
The view blends back over 0.52 seconds with spherical interpolation of
orientation and a matching HUD fade. The rate, ramp and blend duration are
host settings. Native AI control transfer is not implemented.

The trigger sweeps the car's previous and current positions, rejecting
other road levels, walls and large position jumps. The standard damaged-unit
path handles lost sight and retirement. Trigger thresholds, eligibility and
instant safehouse escape are gameplay choices.
The bonus rate comes from inherited attribute `0x7fcee250` at `0x44484f`.
The base clock continues alongside this bonus and a new sighting clears the credit.

## Validation

Set `NFS_MW_ROOT` to the PC installation. The free-roam regression drives
through the gas station before a patrol arrives, while a patrol is nearby,
during a pursuit and with police disabled. It checks the camera, site state,
minimap and in-memory pursuit record.

The capture diagnostic starts an in-memory pursuit at the chosen zero-based
marker. Try 1 for the boat, 5 for the donut
shop, 13 for the gas station or 34 for the water tower. It saves eight frames
from approach to restored driving in `target/pursuit-breaker/<id>/`. Add
`--sequence` after the marker number for a five-second, 24 fps PNG sequence.
Use `--reverse` to approach from the opposite direction and save a separate
take under `reverse/`.

```powershell
cargo run --offline -p rockport-runtime --example pursuit_breaker -- 13
cargo test --offline -p rockport-runtime --lib -- pursuit_sites breaker_ --include-ignored
cargo test --offline -p rockport-assets --lib -- breaker_ --include-ignored
cargo test --offline -p nfsmw-render --lib hud::minimap
cargo test --offline -p rockport-world --lib installed_lane_profiles_and_event_state_change_route_selection -- --include-ignored
```
