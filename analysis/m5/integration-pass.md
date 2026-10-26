# M5 active integration pass

This historical pass continues M5. It does not assert original handling parity.
The subsequent active contact-to-body replacement is recorded in
[force-path-integration.md](force-path-integration.md).

## Integration A: ordinary engine torque blend

Before replacement: `PowertrainConfig::acceleration` applies throttle to positive
base torque; zero throttle contributes no engine torque. Independent body drag,
instant RPM coupling, launch RPM, shifts, efficiency, mass and grip cap are
provisional.

Recovered algorithm: `0x6a0910` evaluates the separate three-sample engine drag
array (+0x3c header, +0x44 samples .7/.8/.9 for this BMW), returning negative
base torque times the interpolated factor. Ordinary branch `0x6afadd..0x6afb07`
blends `positive_torque*throttle + drag_torque*(1-throttle)`. See powertrain.md.

Required dependencies: verified base torque curve, RPM bounds/domain and the
engine drag layout. Those are available. Full crank inertia, clutch/wheel
coupling and gearbox schedule remain separate open dependencies; this change
replaces only the torque blend within the current longitudinal adapter.

Expected change: lifting throttle supplies negative engine torque, and partial
throttle interpolates between drag and positive torque. At full throttle the
existing torque remains the same. Reverse uses the adapter's existing signed
gear convention. NOS/speedbreaker/special engine branches are outside this port.
The body resistance and other explicitly provisional adapters remain documented.

The low-gear open-clutch predicate at `0x6af91d..0x6af98f` is also retained:
first/reverse, engine and coupled RPM at or below idle plus 800 (forward) or
2400 (reverse), and absolute throttle below 0.1 suppress transmitted torque.
This avoids idle engine drag initiating motion. Timed clutch state, independent
crank RPM and native gear selection remain open integrations.

## Integration B: independent front-wheel steering directions

Before replacement: both displayed front wheels rotate by the same angle.

Recovered algorithm: `0x68d6a0` splits input turns into the native rational pair;
`0x69e9e0` passes the two directions to the force caller. Source assembly and
numeric tests are retained in ghidra-wheel-corrected. The split needs the original
chassis wheelbase and front track, not the visually widened wheel offsets.

Expected change: inner and outer front wheels show distinct steering angles with
sign-symmetric turning. This integration uses the existing controller angle as
its input boundary; upstream player steering filtering and kinematic chassis yaw
are still provisional. It does not establish complete native steering response.

## Force-path gate

The playable mass adapter now reads pvehicle+0x38 rather than hardcoding 1300.
The racer factory 0x689820 -> wrapper 0x4e4ea0 (class 0x4a97ec8f) -> owner
0x689020 -> initializer 0x685240 -> rigid body 0x6b59f0 proves this consumer.
The value stays 1300 kg, so this removes a parameter assumption without changing
the trajectory. See rigidbody-findings.md. Native inertia scales [1,2,1] are
also proven, but model collision half-extents remain a dependency.

Loaded wheel routine 0x69da90 and its lock/hysteresis helpers have been ported
with explicit original state and parameters. Before active force integration,
surface factors, BMW numeric inertia and suspension/contact loads must be resolved.
The quantized original angle helper and full rigid-body integration are now ported
as dependency kernels. The runtime snapshot `runtime-globals.json` resolves
`*(0x8f8aa8)+8` to integer 1 across four initialized-session samples; the raw file
contains encoded -2 sentinels. This snapshot does not establish the value in all
gameplay states or provide driving measurements. Full tire/yaw/suspension
integration remains open.

## Observed Rust regressions

`tools/run_m5_integrated.ps1` reproduces five before/after scenarios and retains
CSV/JSON under `integrated-scenarios`. Full-throttle acceleration is unchanged
(0–100 km/h 3.2697 s). The 100 km/h braking fixture now stops in 15.8138 m versus
23.5407 m before, because engine drag adds to the existing provisional service
brake. This is an observed adapter interaction, not validation of original braking
distance. Steering response and cornering still use the provisional chassis path.
The new wheel split uses asset track 1.608 m; the earlier rounded 1.61 test
expectation was corrected after the original-asset test exposed it.

Tests cover full-throttle invariance, lift-off drag, idle, reverse/reset, steering
split signs, invalid configuration, and isolated native kernels. Workspace, actual
asset, map and lint logs are retained with the `integrated-` prefix. Original-game
acceleration/braking/turning/response/cornering measurements remain unavailable;
M5 is still in progress and parity is not established.

The final workspace run has 100 passed tests and 15 ignored opt-in tests.
Three original-asset drive tests, one original executable tire-table test and
five comparison-tool tests pass separately. Clippy with warnings denied and
format checks pass. Sector 141 and bounded Rosewood simulation checks retain
stop/reset behavior; no new geography is enabled. GPU captures retain the
initial, acceleration, braking, steering, handbrake, reverse and reset states;
the steering image was inspected. These runs are regression evidence only.
