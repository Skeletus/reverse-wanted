# M5 vehicle-to-audio bridge evidence

**Correction:**914618/914620 are a resource-selection array, not a proven debug
override. See [native mapping audit](vehicle-audio-mapping-native.md) and
[current integration](vehicle-audio-bmw-mapping-pass.md) for the complete original
DualGinsu plus CAR66 path. Earlier baseline integration statements are historical.

All original executable evidence below is bound to `speed.exe` SHA-256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. Static analysis does not establish live call timing. Bounded Ghidra exports use explicit seeds and no full-program auto-analysis. Raw objdump ranges are exploratory evidence where noted; padded/data bytes outside identified functions are not claimed to be instructions.

## Ownership and callback

`SoundRacer` literal VA `8ade74` is consumed by registrar `8889f0`, which installs factory `6b4c20`. The factory creates an `0xa0`-byte object through constructor `6b4b10`, which calls base constructor `6b45c0`. Constructor exports and source-bound vtable words are in `vehicle-audio-assets-physics-writer/`, `vehicle-audio-assets-source-writer/`, and `vehicle-audio-assets-soundracer-vtables.json`.

`6b45c0` resolves original interfaces through `5d59f0`:

| Sound object offset | Interface identifier |
|---|---|
| `+60` | engine `404020` |
| `+64` | controls `403f90` |
| `+68` | transmission `404010` |
| `+6c` | suspension `404040` |

The constructor passes a source argument packet to `6f4400` and keeps the returned audio owner at `+5c`. The primary SoundRacer vtable is `8ac0fc`; virtual slot `+4` points to `6a4040`. The audio-side wrapper `6e9e40` obtains the provider from its own `+8` and calls that slot with `(audio_owner,out_packet)`. `6a4040` checks that the owner matches the stored `+5c`, verifies the source is enabled, and calls virtual `+28`, which is `694700`. The latter wraps shared writer `694160` and adds optional mode flags.

Audio cache refresh `4b15e0` invokes `6e9e40`, then copies the returned packet into the audio cache at its `+14`. Failed callbacks explicitly clear motion and drivetrain cache values and mark the data invalid. The global source refresh loop `4ba940` calls `4b15e0(dt)` for the source registry at `913e74`; its upstream scheduling frequency remains a separate dependency. No 120 Hz physics/audio equivalence is inferred.

## RPM and controls

`694160` calls engine virtual `+4` and stores its float result before normalization. The engine interface is the same `404020` feed already recovered for the HUD: its getter `6a03a0` reads native filtered Engine `+180`, updated by `6927a0`. Therefore the host should provide its existing native filtered/display RPM to the recovered audio bridge while preserving physical crank RPM.

From `694198..694221`, the normalized audio RPM is:

```
span = f32(engine_attribute[+58] - engine_attribute[+5c])
normalized = 0 when span <= 0
otherwise clamp(f32((filtered_rpm - idle) / span), 0, 1)
out[+04] = normalized
```

Engine attribute `+5c` is original idle RPM; `+58` is original limiter RPM. These are already read from the BMW's original engine layout by `powertrain.rs`. Original extended intermediate precision is approximated by the host floating implementation. `4b15e0` writes this packet `+4` value into cache `+1dc`. Original downstream conversion into the 1000–10000 control domain and asset-specific Ginsu RPM remapping are separate recovered audio kernels, not physical engine changes.

Controls interface `403f90` virtual `+8` returns its control block. Writer `694160` clamps block `+14`, `+18`, and `+1c` to `[0,1]`, writing packet `+8`, `+c`, and `+10`; those correspond to original prepared throttle, brake and handbrake. Steering block `+4` is clamped to `[-1,1]` and stored at packet `+14`. Throttle packet `+8` becomes cache `+1e0`; no vehicle-speed proxy is used.

## Selected gear and highest gear

`694240..694248` calls transmission virtual `+4` and stores its logical selected gear at packet `+18`. `4b19ac..4b19d0` compares that value with cache `+1f0`, updates the selected gear, and sets cache `+1ec` to one only on a change.

Cache `+1fc` is a different value: initializer `4c9cb0`, specifically `4c9ecb..4c9ed1`, reads original transmission ratio-array count through `452940`, subtracts one, and stores the result. It is the highest logical gear (BMW logical 7 = sixth). Thus the `4bc6a0` comparison of current cached gear against `+1fc` is a comparison with highest gear, not previous gear. The port must retain that distinction for original shift/clutch audio transitions.

## Per-wheel bridge

The original simulation wheel index is mapped to audio packet order `[0,1,3,2]`; rear wheel indices are exchanged. `694475..69448c` proves the mapping. `4b15e0` stores four audio records, each `0x44` bytes, starting at cache `+bc`.

| Cache record field | Original writer | Verified source |
|---|---|---|
| `+bc` | `694498..6944e5`, packet `98+8*j` | suspension `v30(i)` longitudinal slip velocity with deadzone `±v34(i)*0.2` |
| `+c0` | `6945bf..6945d1`, packet `9c+8*j` | negative suspension `v38(i)` lateral velocity |
| `+c8` | packet `1c+4*j`, then `4b190d..4b1917` | `1 - suspension.v4(i)` grip ratio |
| `+cc` | packet `d8+j`, then `4b18d0..4b18e1` | suspension `v24(i)` contact boolean |
| `+f8` | packet `b8+4*j`, then `4b194b..4b1955` | suspension `v18(i)` normal load |
| `+c4` | packet `c8+4*j`, then `4b1980..4b198a` | suspension `v28(i)`; its getter is tracked separately |

The longitudinal deadzone is the original branch sequence: subtract the positive bound above it, add the bound below its negative, otherwise return zero. The multiplier is executable float `895074 = 0.2`. This is a velocity deadzone on the existing physical slip signal, not an invented slip-angle squeal threshold.

The suspension vtable identified by the native worker at `8abac8` resolves `v4=6a94b0` → wheel `+110` grip ratio, `v18=6a9550` → `+d4` normal load, `v24=6a9650` → wheel `+78 > 0`, `v30=6a94f0` → `+f0` slip velocity, `v34=6a9510` → `+124` slip threshold, and `v38=6a9530` → `+130` lateral velocity. These are existing native Rust wheel diagnostic signals. The body angular velocity or steering key is not substituted for them.

Additional common cache values `+23c/+240` come from packet `+34/+38`, written by suspension virtual `+60/+5c`, respectively, inside the wheel loop (`6945a9`, `6945b4`). Their getters are now recovered as `68d540/68d340`: rear/front mean lateral velocity magnitude divided by body linear speed, capped at one. Both require body speed greater than one and a positive `IVehicle.v90` result. The front channel additionally requires mean front steer in turns times mean front lateral velocity to be negative. Steer radians are converted with original float `890964 = 1/(2*pi)`.

The active `skid_motion_ratios` port preserves those branches. `IVehicle.v90` resolves to `6881b0` through vehicle vtable `8aa828` and reads interface `+70` (owner `+11c`), but that cache's producer and complete semantics remain unresolved. Playback explicitly reuses the existing signed forward-speed adapter for this gate. The denominator is verified body velocity magnitude through `8ac390+2c -> 6711b0`, rather than signed forward speed. The native ledger covers the subsequent `4c4b90` wheel audio controller and `4ed9b0` 22-word skid packet.

The untyped decompiler loses x87 return values across several suspension virtual calls and emits incorrect zero expressions in the wheel loop. The assembly is authoritative for these stores. Function `694160` is exported in `vehicle-audio-assets-physics-base/0x694160.txt`; `4b15e0` and wrapper `6e9e40` are in `vehicle-audio-assets-rpm-bridge/`.

## Audio profile initialization

Initializer `4c9cb0` builds the original pvehicle reference at cache `+200`, then `4d5a90` chooses the engineaudio collection. `4d21f0` queries pvehicle field `50eab0e6` and obtains its actual array count through `452d40`. `4d5a10` bounds the selected index to count minus one; `454810(field,index)` returns the corresponding original AttribRef. `4d23f0` and `452430` recover its node key, and `456050` resolves class `50eab0e6`. The resulting reference is installed at cache `+214` and later consumed by `4e4fd0`.

Both original BMW arrays have one element. For count one, every original tuning branch in `4d5a10` resolves index zero. The installed ordinary selected profile is therefore node `799fb9ea` (`tvr_cerb`, TVR Cerbera acceleration/deceleration GIN and CAR66 bank). Selecting the separately named BMW LagSeca file would contradict this original ordinary route. One owner route can substitute the first resident resource key through `4b9cd0`; the globals are dynamic resource-selection data/count, not a proven debug override. No original-process key was observed for the recording.

`vehicle-audio-assets-selection/` contains initializer/selector/count-getter evidence. Additional bounded original assembly exports document `452d40` array-count behavior and the selector's original integer branches. The profile loader follows these relocated asset references, and sparse values `38afe02e` and `e3836473` follow original collection inheritance rather than assumed defaults.

This bridge work modifies no physics, transmission, suspension, camera, or map code. Remaining overall audio dependencies and active host integration are documented by the main audio pass and native/skid ledgers.
