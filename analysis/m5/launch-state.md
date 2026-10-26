# M5 launch transient and restoring body torque

Target executable SHA256:
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
Port: `crates/nfsmw-vehicle/src/native_launch.rs`.

## 0069eac0 launch/countersteer transient

The bounded standalone export is retained in
`ghidra-launch-state-valid/0x69eac0.txt`, with complete assembly. Its ECX
points to suspension `+10c`, not to the complete suspension object. The
packet is `{u32 flags, f32 timer, f32 scale, f32 idleTime}` at relative
`0/4/8/c`, corresponding to suspension `10c/110/114/118`.

Caller `006a9b40` invokes this only for context `+cc==2`, full throttle and
context `+c8!=1`; otherwise it resets the complete packet to `{0,0,1,0}`.
Arguments are dt, context forward velocity converted to mph, largest
positive prior wheel slip velocity, its wheel ordinal, and body slip turns.

When flags are zero, speed below 20 mph and slip greater than .5 start the
transient. Scalar curve `008f8fa8` points to `008f8cdc` with six `(x,y)` pairs:

```text
(0,1), (5,.8), (9,.9), (12.6,.833), (17.1,.72), (25,.65)
```

Scale becomes curve(slip) times `008ab698=0.7142857313156128f`.
Flags become truncation of `(1.5-curve(slip))*6+(wheelOrdinal&1)`;
`008f8d20` is integer **6**, consumed by FIMUL. Timer starts at
`008f8d1c=2` seconds and idle time at zero. Flags are subsequently consumed
as bits by the recovered differential; do not replace them with a Boolean.

While active, forward speed above `008aac18=5` mph and absolute body slip
above `008f8d10=.5` radians reset the packet. Otherwise slip below
`008f8d0c=.5` accumulates idle time and resets after `008f8d14=1` second.
Slip at least .5 clears idle time and decrements the countdown timer. A
strictly negative timer decrements integer flags and resets the timer to
two; an exactly zero timer does not decrement flags that step.

## 0046f7c0 scalar curve, not a pair-valued curve

`ghidra-launch-state-valid/0x46f7c0.txt` establishes a scalar piecewise curve:
object `+0` is a pointer to `(x,y)` pairs, object `+4` is pair count. It
clamps to endpoint Y values and calls `00653740` for interpolation. The
bounded follow-up `ghidra-launch-lerp/0x653740.txt` confirms its exact form
`t*next + (1-t)*current`; the port preserves that evaluation form. It
writes **one float**, not two components. `piecewise_curve` rejects invalid
empty/nonmonotone inputs where the original would leave the output storage
unchanged. Valid initialized game curves do not take that invalid branch.

## 006a9760 restoring torque side effect

`ghidra-controls-typed/0x6a9760.txt` and the new `0046f7c0` export close the
previously ambiguous output stack storage. At `006a9a49`, after two PUSHes,
`[ESP+1c]` is original `[ESP+14]`, the curve's scalar output; at `006a9a50`,
`[ESP+18]` is original `[ESP+10]`, angular context `+94`. Thus the result is:

```text
worldTorque = bodyUp * (contextA4 * assistAmount *
    scalarCurve938210(abs(bodySlipRadians)) * angularContext94 * -4)
```

`00401b80`, retained in `ghidra-launch-state-valid/`, multiplies that scalar
by the world vector context `+10..18`. The original branch requires positive
assist amount, angular context times slip radians below zero, and prior
contacted wheel count at least two. `rear_assist_torque` supplies the vector;
the caller retains these original branch gates and the initialized runtime
scalar curve at `00938210` explicitly.

Body interface virtual `+94` resolves to `00697680` (rigid-body evidence).
It adds this vector to the **torque accumulator**, rather than directly
modifying linear velocity or applying an impulse. The ordinary body
integrator applies dt later. This correction must be accumulated before the
next body pass and must not receive an extra dt factor.

The separate owner callback request remains the existing control module's
responsibility: under its speed/slip/transient gates it receives
`assistAmount*dt*.5`. It is not the body torque vector.

## Validation and limits

Three tests cover native count/scale initialization and wheel parity,
strict countdown/idle/slip reset boundaries, scalar interpolation and the
restoring angular-torque sign. These are arithmetic/branch fixtures, not
matched original driving measurements. Runtime curve938210, context A4,
caller modes and body torque accumulation remain explicit integration data.
The initialized scalar curve is now captured read-only in
`runtime-force-curve.json`: metadata `00938210` points to `00938364`, count
seven, with `(x,y)` pairs `(0,0)`, `(.261799395,.1000000015)`,
`(.52359879,.449999988)`, `(.785398185,.850000024)`,
`(1.04719758,.949999988)`, `(1.553343058,1.149999976)`,
`(1.57079637,0)`. These establish that initialized session's dependency,
not matched handling measurements.
The first bounded recovery attempt also seeded `0069eb90`, which was inside
the launch function and failed function creation before exporting; the valid
retry removed that seed. Only `ghidra-launch-state-valid` is used as algorithm
evidence.
