# M5 chase-camera executable evidence

Target: installed `D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe`, SHA-256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. This is static executable evidence, not observation of original-game execution. Bounded Ghidra 12.1.4 imports use `-noanalysis`, explicit entry seeds, assembly, direct calls, and raw PE data. Files contain complete decoded seeded bodies, but incoming cross-references are bounded to these seeds. Do not infer absence of callers from their xref sections. The early `chase-camera-native-seeds` pass intentionally retains unsuccessful/mid-function seeds; rely on the corrected `core`, `chase`, and `typed` exports for conclusions.

## Selection and state

| Address | Recovered role | Evidence |
|---|---|---|
| `0x480d20` | CameraAI constructor; assigns vtable `0x895110`, owns vehicle state at `+0x24` | `chase-camera-native-core/0x480d20.txt`, named string `CameraAI` at `0x895104` |
| `0x485ba0 -> 0x484c20` | Vehicle-bound camera mover construction; requires matching CameraAI owner and valid vehicle interface | raw assembly around `0x485ba0`, constructor export |
| `0x484c20 -> 0x481bd0` | Creates primary type-1 follow camera; retains state pointer and selected camera index | `chase-camera-native-core/0x484c20.txt` |
| `0x481bd0` | Type-1 constructor; vtable `0x894cc8`, selected index `+0x98`, first-update flag `+0xa4`, five interpolation state allocations | `chase-camera-native-chase/0x481bd0.txt` |
| `0x894cc8 + 0x08 -> 0x47d3c0` | Primary follow-camera update, delta time supplied by caller | `chase-camera-native-chase/0x47d3c0.txt`; raw PE vtable |
| `0x484fc0 -> 0x47aa20` | TrackCarCameraMover builds type 6; separate camera mode, not the primary follow algorithm | `chase-camera-native-core/0x484fc0.txt`, named SEH type-registration string |

Type-1 state: `+0x80` is camera vehicle state; `+0x84` scalar angle/FOV interpolator; `+0x88` eye offset vector interpolator; `+0x8c` target offset vector interpolator; `+0x90` heading vector interpolator; `+0x94` up-vector interpolator; `+0x98` requested profile index; `+0x9c` active index; `+0xa0..a4` mode/reset flags; `+0xa8/+0xac/+0xb0` event millisecond timestamps; `+0xb4` transient suppression timer; `+0xd0/+0xd4` transient magnitudes and `+0xd8/+0xdc` countdowns; `+0xe0` five-sample vector average. Names are analyst descriptions of consumers, not recovered symbols.

## Profile and speed dependency

`0x4713c0` selects camera attributes from seven AttribRefs on vehicle-camera state `+0xec`, copied to `+0x100`. Its layout pointer is `+0x108`; camera output profile occupies `+0xc8..+0xe0`. The camera index and field hashes are:

| Index | Getter | Attrib field hash |
|---|---|---|
| 0 | `0x467d70` | `0x585517f3` |
| 1 | `0x467df0` | `0xd74c1435` |
| 2 | `0x467d90` | `0x0c2da793` |
| 3 | `0x467dd0` | `0xccf03cb3` |
| 4 | `0x467e30` | `0x10204a90` |
| 5 | `0x467db0` | `0x4b675dc8` |
| 6 | `0x467e10` | `0xd76a6fad` |

An out-of-range index falls back to class `0x93c171e4`, node `0xeec2271a`, labels profile index 3. Each array chooses element 1 iff `0x6bf530` returns 3, otherwise element 0. This branch's runtime context requires separate identification; the two elements must not be called low/high-speed samples. Profile fields: output `+2` = layout `+0x58` angle converted degrees to 16-bit turn units; output `+4` = layout `+0x28` divided by positive vehicle state `+0xc4` (otherwise divisor 1); output `+8` = layout `+0x48`; output `+0xc` = layout `+0x18`; output `+0x10` = layout `+0x38` angle converted to turn units; output `+0x14` = layout `+8`; output `+0x18` = layout byte `+0x6c`. The `+2` angle enters local pitch geometry; `+0x10` enters the scalar FOV filter. Initial provisional naming of these two angles was corrected using actual attribute values and consumers.

`0x47d3c0` computes `clamp(vehicle_camera_state[+0x10] * 0.014084506779909134, 0, 1)` and samples descriptor `0x8ee040 + profile_index * 20` through `0x46f2b0`. The scalar is stored at `0x895078` (approximately 1/71). The descriptor has two 176-byte records, not camera distance/FOV offsets: these provide interpolation durations, velocity-response weights, vector limits, and other response parameters. Exact seven descriptors and all 44 raw float fields per keyframe are extracted in `chase-camera-native-parameters.json` by `tools/extract_m5_camera_data.py`; no unknown field is silently named or guessed.

## Verified dependencies

`0x46f2b0` interpolates a 176-byte camera response record, with explicit first/last endpoint copies. Its blend dependency is `0x46ab60`. `0x46f410` is the corresponding scalar table sampler. Both call `0x7c4b80` for x87 conversion; exact out-of-range/negative behavior must be preserved if generalizing beyond admitted camera domains.

`0x6513c0` is the scalar cubic Hermite transition state machine, with a phase, current/target value and derivative, duration, coefficients, state and recompute flag. `0x651980` applies it independently to vector components at strides `0x2c`. `0x651790 -> 0x649cb0` retargets a vector, marking changed components state 2. This is not the Rust camera's previous exponential smoothing. The ordinary chase update advances transitions with `(delta_time, 0, 0)` before retargeting them in `0x47cf00`, so caller order is observable. The constructor sets flag `+0x2a=1`, which leaves state 2 unchanged: the coefficients and phase are rebuilt on every update, carrying the normalized derivative. Conventional Hermite interpolation with derivatives rescaled by duration would differ.

`0x478b70` maintains an exact fixed-capacity running vector average. The type-1 constructor chooses five samples. It subtracts the overwritten sample, adds the new sample, outputs sum/count, and advances a wrapped cursor. This filter is per camera update, not automatically a five-physics-tick filter.

### Ordinary geometry and portable kernels

The new `crates/nfsmw-drive/src/native_chase.rs` ports the ordinary type-1 path; its activation and vehicle/scene adapters are owned by the playable integration. The following equations and data are recovered, not fitted to the video:

* `0x46b1f0` reflects velocity against the vehicle direction when their dot product is negative (`v += forward * (-2*dot)`), normalizes velocity, and blends it with vehicle direction. The weight is the native piecewise linear curve `(8,0),(13,1)`, constructed by `0x884ee0 -> 0x653770` from `0x8ee02c`, sampled through `0x653790`. Its vertical component also has an event-timer modifier; ordinary event-free operation suppresses that component. The scalar response durations also add vehicle state `+0xac/+0xb0`; these event-dependent additions remain isolated.
* `0x47ce80 -> 0x46f4a0` scales the selected distance by a five-point vector table at `0x8ee0cc`: `(1,1),(1,1),(1.02,1),(1.125,1),(1.2,1)`, sampled at `speed*4/state[+0x14]` if that denominator is positive. Height therefore stays unchanged in this table. The denominator acquisition is now closed: `0x4725d0` calls wrapper `0x40e440`, which queries **transmission interface `0x404010`**, then calls slot `+0x1c`. The already established table `0x8ab720` maps this to `0x692580 -> 0x66c610`, implemented in Rust as `native_controls::engine_tire_mix_divisor` from original engine, transmission and tire layouts. The existing asset-derived divisor is the verified feed; no 350-km/h constant is justified. Early pseudocode mislabeled this indirect call as `_UNK_004040e0`; decoded wrapper and caller assembly correct that artifact.
* `0x468fa0` recovers the response acquisition: copy the supplied vehicle matrix into camera state `+0x50`, its translation into `+0x20`, supplied velocity into `+0`, and its magnitude into `+0x10`. When `dt>0` and anchor displacement times `(1/dt)` is strictly below **300 m/s** (`0x894ae4`), set response `+0x40` to vehicle-frame transform of `[(new_speed-old_speed)*(1/dt),0,0]`; otherwise set it to zero. Thus this response is a scalar speed derivative along the vehicle frame, not the full vector acceleration derivative. Constructor acquisition uses `dt=0`; the Rust `VehicleCameraState` preserves that reset behavior. Exports: `chase-camera-native-acquisition/0x468fa0.txt` and independent raw assembly `chase-camera-native-acquisition-raw.txt`.
* `0x47cdd0` samples those acquired response components through the scalar curve at `0x8ede54`: `[-1,-0.1,0,0.1,1]` over `[-30,30]`, then multiplies by 30. Its five-sample average is transformed into the camera heading frame. Profile response weights and component limits generate offsets for eye, target and up.
* In chase indices 2..6, local eye is `(distance, lateral_offset, height)`; local target is `(0,0,height+tan(pitch)*distance)`, before the verified filtered response offsets. `0x46b410` builds the direction-based vehicle-relative frame and translates with the current vehicle-camera anchor. The old host algorithm's exponential smoothing of world position is absent from this ordinary native path.
* `0x45db30` uses range reduction and a ninth-order sine polynomial, with constants preserved by float bit patterns in the Rust module. `0x45dbf0` shifts its input by one quarter turn for cosine. `0x45ded0` is `atan2(second,first)` implemented with a 16-bit-turn lookup table at `0x8ecb70` and integer interpolation. The final camera FOV path takes the scalar filter output, halves the angle, computes sine/cosine, then calls `atan(1,tanHalf)` and doubles the result. This preserves the profile angle up to native approximation/quantization; it does not establish a horizontal/vertical projection conversion.
* The main update uses the filtered up-vector X and Y but writes its native Z component explicitly to 1. Unlike eye/target, this vector is passed directly to world-space `0x6cf0a0` and is **not** multiplied by the heading matrix. `0x472740` supplies camera-world coordinates `(physics.z,-physics.x,physics.y)`; the Rust output therefore converts native up `(a,b,1)` to host `(-b,1,a)` directly. An initial draft rotated up through the eye/target heading frame; the static caller review corrected it before final integration validation.

The module's world-Y-up conversion, original context array selection, scene banking/near-object up contribution (`0x47c440`), transient event response (`0x4741f0`, timers), procedural camera motion (`0x47bec0 -> 0x467420`), collision/terrain correction (`0x470fe0/0x47c6f0`) and renderer aspect semantics are separately named integration boundaries. `0x47bec0` writes four-component motion-amplitude/frequency parameters into the output camera and evaluates a time-dependent motion helper; it must not be mislabeled as solely scene collision. Static port coverage must not be described as full original camera execution parity.

## Boundaries

Parallel follow-up recovered scheduler dispatch and primary-view projection;
see [cadence/projection evidence](chase-camera-cadence-report.md) and
[active integration](chase-camera-pass.md). Projection/cadence unknowns in the
earlier static notes above describe that recovery stage, not the final active
integration. The final remaining adapters are listed in the integration report.

Static reconstruction is in progress. Manager cadence, camera collision/terrain correction, render projection/aspect conversion, original runtime mode selection and any owner overrides must be connected before claiming the entire subsystem is faithful. Readonly response-table extraction and isolated native kernel recovery alone do not justify replacing unresolved behavior with ordinary vehicle-camera formulas.

## Acceleration response sign audit

A later visual review questioned whether launch response was reversed. The original assembly is unambiguous: `0x469061` loads new speed, `0x469069` subtracts old speed, and `0x469072` multiplies by inverse delta time. Far-profile response weight at byte `0x40` is negative. Positive longitudinal speed acceleration therefore makes the negative eye distance more negative (pulls back); deceleration moves it toward the car. No sign change was justified.

`chase-camera-current/camera.csv` separates these inputs: launch at 1 s has W held, 36.29 km/h, boom 6.042 m and projected all-car width 291.32 px; at 2 s W remains held, 84.00 km/h and boom 6.387 m. The 10-s launch frame is already **coasting with throttle 0**, at 119.31 km/h and boom 4.697 m. Comparing that coast frame against original-game acceleration would reverse the interpretation of the evidence. All-car projected width also differs from a manually measured wing width; the two metrics must not be conflated. These unmatched observations do not establish visual parity.
