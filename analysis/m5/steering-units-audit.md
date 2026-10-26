# Independent player steering units and caller audit

Evidence target SHA256:
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
This pass reuses the retained `ghidra-steering-typed` and
`ghidra-wheel-corrected` assembly; it changes no suspension or tire grip.

## Verified units and signs

`0069da90` calls `005cb5d0` at `0069dc73` and stores the result in wheel
`+118`. The dependency `0045ded0` returns an integer angular unit; its caller
sign-extends the 16-bit result and multiplies by `1/65536`. Therefore wheel
`+118` is **signed turns**, not degrees, radians or longitudinal slip.
The same tire routine multiplies it by TAU for its sine coupling. Wheel `+f0`
is the separate longitudinal slip velocity and must not feed this steering
dependency.

`0068eb5f..0068eb87` reads rear native wheel 2 and 3 `+118` and multiplies
each by `00890960=360`, converting turns to degrees. The positive raw steering
branch increases the maximum to at least the positive rear-wheel-3 angle.
The negative branch increases it to at least the negated negative
rear-wheel-2 angle. These are directional branches, not an absolute mean of
the two angles.

When neither directional branch applies, input-history mean magnitude at
least `.5` preserves the prior maximum stored at suspension `+12c`: native
subtracts `dt*00890968`, and that global is zero. Both paths cap the maximum
at 45 degrees. Input mode 2 returns 45 immediately, without updating `+12c`.
The regular player helper subsequently multiplies the maximum by tire
layout `+48` and raw normalized steering, applies its degree-domain rate
limit, stores degrees at suspension `+11c`, then returns turns via `/360`.
`0068d6a0` converts these returned turns to radians using TAU before deriving
individual wheel directions.

## Speed and history inputs

Both `0068e9e0` maximum curves and `0068ec70` response speed curve read
**signed local forward velocity at context `+48`**. They do not take absolute
speed, vector magnitude or an mph/km/h conversion. In the native world meter
basis that component is meters per second. Negative values naturally clamp
to the first curve sample through `006533b0`.

`0068ec70` derives input rate from raw steering minus the **previous mapped
steering** at suspension `+130`, divided by dt. It updates the .15-second
rate history before computing the response. `0069e820` then stores this
step's mapped steering and updates the .55-second input history. The existing
`PlayerSteeringHistory` implementation preserves that order. It must not be
fed an already-smoothed host steering angle.

The maximum helper additionally uses throttle, braking and handbrake:
its factor before the speed scalar is
`1-((throttle+1)-(handbrake+brake)*.5)*.5`, with executable multiplier
`008f8ab4=1.45f`. It consumes the prior input-history mean, optional owner
modifier and transient `+1a4`. Those dependencies must remain explicit;
substituting a new rational speed curve would not reconstruct this helper.

## Integration boundary and expected change

The remaining active host approximation applies a speed-dependent target
and exponential `min(9*dt,1)` smoothing before entering native forces.
The recovered player path instead has a finite, history-dependent angular
rate and a maximum affected by rear tire slip. Replacing that approximation
is justified only with the recovered maximum helper and controller mode.

Place the native steering update after the current native body pass and
local-velocity calculation, before wheel forward vectors/contact forces.
Its rear tire angles come from the previous wheel force step, while its body
velocity comes from the current integrated body state, matching context
construction `0069d4d0` followed by `0069e9e0` in `006aa020`. Advancing player
histories in both the generic host step and native step would duplicate samples.
Reset must reconstruct angle, mapped input and both histories.

This audit identifies caller/unit boundaries and supports integration of
verified steering. It does not supply matched original-game turning radius,
steering response or cornering measurements and does not establish parity.
