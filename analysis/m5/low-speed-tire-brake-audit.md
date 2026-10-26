# Low-speed tire/brake source audit (2026-10-14)

Scope: the original loaded/unloaded wheel kernels and their resting-state boundary. This is an executable-to-Rust audit, not matched original-game driving telemetry. Suspension and active tire arithmetic were left unchanged.

## Evidence and active routines

All cited exports identify speed.exe SHA256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. The parameter-corrected `ghidra-wheel-corrected/0x69da90.txt` is authoritative alongside its assembly. The earlier untyped `ghidra-dynamics/0x69da90.txt` has misleading x87/argument pseudocode and must not establish semantics by itself.

- `69da90` loaded tire: `native_tire::update_loaded_wheel`, active through `NativeForcePath::accumulate_wheel_forces`.
- `68e220` wheel-lock decision: `native_tire::update_lock`, active from loaded and unloaded wheel paths. Source `ghidra-kernels/0x68e220.txt`.
- `68e2e0` spin-direction hysteresis: `native_tire::update_spin_direction`, active after angular integration. Source `ghidra-kernels/0x68e2e0.txt`.
- `68e370` unloaded wheel: `native_tire::update_unloaded_wheel`, active when suspension contact geometry is absent.
- `69d120` post-wheel stop/low-speed correction: `NativeRigidBody::apply_native_stop`, already active after wheel-force accumulation. Source `ghidra-stop-wheel/0x69d120.txt`. Root investigation separately audits its body dependencies and integration order.
- `6a9570` stop callback sets only wheel `+d0` angular speed, without clearing `+134` lock state (`ghidra-stop-wheel/0x6a9570.txt`).

## Verified low-speed behavior

For absolute contact longitudinal velocity at least 1 m/s, braking adds the original asset-scaled brake/handbrake torques opposed to wheel angular speed, provided the wheel is unlocked. Below 1 m/s, the kernel instead adds `-brake * contactLongitudinalVelocity * suppliedLoad / radius` and the equivalent handbrake term to `+e4`. This is velocity-dependent damping, not a constant brake torque. The low-speed branch attenuates `+e0` drive torque by handbrake; regular braking does not disconnect shaft torque in this kernel.

Locking uses a separate asset axle brake-lock factor: compare `radius * suppliedForce + global8f8fe0 * abs(omega)` with `(handbrakeTorque + brakeTorque * axleLockFactor) * global8f8fe4`. A successful comparison zeroes omega, and sets locked only when the threshold exceeds 1. Loaded-wheel lock evaluation requires slip magnitude greater than global8aabe0 AND nonzero lateral or longitudinal contact velocity. At exact rest, this callback is skipped. Thus a braked wheel at exactly zero velocity need not become locked in this kernel.

Prior grip ratio at least 1 and an unlocked wheel uses `(driveTorque + otherTorque) / radius`, plus the original acceleration correction `(previousWheelAccel * radius - measuredContactAccel) / radius * wheelInertia`. A single nonzero force at zero shaft torque is therefore insufficient to identify residual drivetrain torque: prior wheel `+108`, prior contact speed `+fc`, and finite-difference contact acceleration are necessary diagnostics. On an unsaturated next step, angular acceleration follows contact acceleration, so this contribution can disappear even while the body responds to the previously accumulated force.

Spin-direction hysteresis prevents a single angular step crossing from previously positive to negative spin or vice versa, forcing omega to zero on that crossing. Its near-zero state permits a later reversal. It does not clamp chassis linear velocity or displacement.

The loaded-wheel audit found no verified mismatch in these branches. At no input, `69d120` does not indiscriminately zero forward velocity: its brake-hold branch requires brake or handbrake, no throttle, all wheel contacts, speed below .5 m/s, low angular motion, and the body flag gate. Its other low-speed branch primarily changes selected local components. Consequently, a universal no-input speed clamp would replace original behavior without evidence.

## Regression additions

Three branch tests were added to `native_tire.rs`, using explicit synthetic fixture values rather than claiming BMW calibration:

1. Exact rest regular braking preserves transmitted drive torque; handbrake attenuation removes it. The lock callback is not fabricated at zero contact velocity.
2. Low-speed brake damping opposes positive and negative contact velocity symmetrically, without inventing wheel lock.
3. Prior wheel acceleration can create one step of longitudinal force despite zero current shaft torque; the unsaturated state then clears that prior acceleration contribution.

Run `cargo test -p nfsmw-vehicle native_tire::tests --offline`.

## Diagnosis boundaries

This audit alone does not establish the reported creep cause. Required measured separation is actual displacement/velocity versus rounded HUD, shaft torque versus tire acceleration correction, wheel lock/contact oscillation, and longitudinal gravity/surface slope. Record the stop routine return branch and both before/after wheel angular speeds. Holding the brake and releasing it are distinct scenarios; a displayed 0 km/h is not evidence that native speed is exactly zero. Original low-speed behavior still requires matched keyboard/default-tuning original-game measurements.
