# M5 loaded and unloaded wheel force kernels

Target: `D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe`, SHA256
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.

Implementation: `crates/nfsmw-vehicle/src/native_tire.rs`. Semantic field names
are inferred, with original object offsets beside every field. The algorithm
and branch ordering come from the original assembly, not a conventional tire
model. This module is a recovered kernel; it does not establish playable
handling parity, contact fidelity, or original suspension-load fidelity.

## Evidence and dependencies

The typed exports in `ghidra-wheel-corrected/` retain assembly and direct call
references. Relevant entries are:

| Entry | Recovered operation | Native implementation |
|---|---|---|
| `0069da90` | Loaded wheel force, force capacity, slip relaxation and spin integration | `update_loaded_wheel` |
| `0068e370` | Unloaded wheel braking, rotational integration and cleared contact forces | `update_unloaded_wheel` |
| `0068e220` | Brake lock test, separate lock multiplier, omega reset | `update_lock` |
| `0068e2e0` | Wheel rotation sign hysteresis | `update_spin_direction` |
| `0068e180` | Rear-wheel speed grip modifier | `rear_modifier` |
| `0068e090` | Adjacent slip-angle curve blend and load lookup | `lateral_curve` |
| `006533b0` | Sampled curve interpolation and endpoint clamp | `TireCurve::evaluate` |
| `005cb5d0` / `0045ded0` | Deadzone and table-based quantized angle | `original_slip_angle_turns` |

The angle dependency was separately recovered using:

```text
python tools/run_m5_ghidra.py --project m5-tire-angle --output ghidra-tire-angle 0x5cb5d0 0x45ded0
```

Its complete bounded disassembly and pseudocode are preserved in
`ghidra-tire-angle/`, with the run log alongside that directory. `0045ded0`
uses the 257 unsigned-short lookup samples at `008ecb70`, takes a min/max
component ratio times `65536` (`00893348`), truncates through `007c4b80`,
interpolates adjacent table entries using eight integer fraction bits, and
applies quadrant symmetry. The caller sign-extends AX and multiplies by
`1/65536` (`00890980`). Its result is **turns**, not radians or degrees.
`005cb5d0` first zeros each component with absolute magnitude at most
`1.0e-6f` (`008a2f9c`). `0069da90` later multiplies this angle by
`6.2831854820251465f` (`008aabd8`) for its longitudinal coupling sine.

The input angle remains explicit so callers can use the recovered helper
with actual extracted lookup samples. The module never substitutes `atan2`.
The seven load curves and every executable global are explicit inputs.
`[008f8aa8]+8` is consumed with **FIMUL**, so `lateral_scale` is an integer;
its initialized executable bytes must not be treated as a runtime value.
The read-only initialized original-game snapshot in `runtime-globals.json`
(PID 21372) resolves the pointer to `016e1818` and captures integer **1** at
`016e1820`; it also captures `00938298` as `0.4470300078392029` and the six
curve-zero samples at `009377d8` as zero. This establishes values in that
initialized session, not a universal value across all game states or a
matched driving comparison.

## Expected behavior when integration dependencies are satisfied

The existing lateral damping and direct yaw approximations can be replaced
only together with wheel-local velocities, load/contact inputs, per-wheel
torque allocation and body force/moment accumulation. This kernel predicts
separate lateral and longitudinal forces rather than directly changing yaw.
Unsaturated grip derives lateral force from recovered load curves, while
the sliding branch resolves the combined wheel slip vector. The resulting
force vector shares a load-dependent capacity; saturation changes both force
and spin relaxation. Braking can lock a wheel, and the sign state prevents
one integration step from reversing rotation across zero.

The exact low-speed branches are retained, including `longitudinal <= 1`
(not absolute longitudinal speed) scaling lateral force by
`min(abs(lateral), 1)`. The high-speed torque sign depends on wheel omega;
near-zero omega does not invoke an invented zero torque sign. Per-surface
`+e4/+ec/+f0` factors, wheel friction/grip multipliers and the separate brake
lock factor must be supplied explicitly. There are no guessed defaults for
them. Wheel object drive/other torque accumulators are caller-owned and must
be reset or assigned according to the recovered update caller each step.

## Validation and remaining limits

Five standalone Rust tests pass: original curve interpolation/clamping;
angle axes, quadrants, deadzone and integer quantization; lock and rotation
hysteresis; unloaded torque integration; and sliding force capacity/sign with
finite rotational state. Fixture globals are explicitly synthetic where
needed to isolate branch behavior. They are not a BMW calibration or matched
original-game measurements.

The original uses x87 intermediate precision. This implementation uses Rust
`f32` operations and the host `sqrt`/`sin`; it does not claim bit-identical x87
rounding. Curve data, runtime globals, original contact loads and full body
force integration remain caller dependencies. Original-game acceleration,
braking, turn response and cornering measurements are still required before
claiming handling parity.

An additional opt-in test in `tests/original_tire_tables.rs` reads the actual PE
sections and native lookup table/first file-backed load curve without embedding
the executable. It verifies monotonic table endpoints, angle signs/deadzone
contracts and actual curve interpolation. It passes against the ledger's local
executable (`original-tire-table-tests.log`). This closes the real-data lookup
contract; it is not a force trace or an original driving comparison. The runtime
integer multiplier snapshot is separately retained in `runtime-globals.json`.
