# M5 native drivetrain torque allocation

Static original executable SHA256
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
Bounded exports in `ghidra-differential` retain 0x68efa0,0x68f0d0,0x401ae0,
0x401d10 and0x6678f0, with assembly authoritative over unresolved signatures.
Reproduce: `python tools/run_m5_ghidra.py --project m5-differential --output
ghidra-differential 0x68efa0 0x68f0d0 0x401ae0 0x401d10 0x6678f0`.
The original angle helper0x5cb5d0/0x45ded0 and table are separately recovered
in the native tire module; no atan2 substitute is introduced here.

## Differential packet and weighted split

0x68efa0 receives ECX pointing to a32-byte packet and one byte stack flag:

| Offset | Meaning established by0x68f0d0 call-site assembly |
|---|---|
| +0/+4 | paired wheel angular velocities (+0xd0), or axle sums for center differential |
| +8/+0xc | integer contact booleans, positive wheel+0x78 (axle-any for center) |
| +0x10 | initial first-output bias |
| +0x14 | native differential coefficient |
| +0x18/+0x1c | returned paired output weights |

If either contact is false, stack flag true, or coefficient <=0, output is
`[bias,1-bias]`, with no clamp. Otherwise compute:

```
a=(1-bias)*omega0;
b=bias*omega1;
d=abs(a+b);
if d > native_epsilon:
  out0=(1-coefficient)*bias +abs(b)/d*coefficient;
  out1=(1-coefficient)*(1-bias)+abs(a)/d*coefficient;
else:
  out=[bias,1-bias];
clamp each output separately to[0,1];
```

Native epsilon0x8aabe0 is float1e-6. The denominator is the absolute signed
sum, not a sum of absolute values; opposite speeds can trigger the epsilon
branch. Do not normalize clamped outputs. f32 stores occur in the weighted
terms, reciprocal and outputs; Rust uses f64 around observed storage points
without claiming bit-identical x87 precision.

## Full axle allocation path0x68f0d0

Engine interface+0x20 supplies total drive torque. Transmission layout+0x70
supplies front bias. Array at+0x2c has differential coefficients at+0x34,
+0x38 and optional+0x3c. BMW race layout has **front/rear0.8, center0,
front bias0**. Therefore the ordinary BMW axle weights are[0,1] and all
engine torque reaches the rear axle before paired-wheel processing.

If center coefficient >0, helper0x68efa0 instead uses summed front/rear wheel
angular velocities, axle-any contact flags and front bias to choose axle
weights. Each axle with abs(engineTorque*axleWeight)<=1e-6 is skipped.
Paired wheel bias starts0.5. Suspension flags+0x10c bit0 set bias to
0.5*suspension+0x114, multiply second tire factor by that scalar, and force
base split. Otherwise bit1 sets bias1-0.5*scalar, multiplies first tire factor
by scalar and forces base split. Both bits set follows bit0, as native code.

Without those flags, the routine applies a separate asymmetric countersteer
correction using wheel+0xf0 and +0x130, context+0x40/+0x48/+0x8c and axle
weight. Field-offset names are retained in the Rust API because their upstream
state meaning is a separate dependency. Their weighted pair averages are
computed with0.5 factors. Subtract context+0x40 from average+0x130; require
that difference*steering>0 and average+0xf0*axleTorque>0. Subtract context+0x48
from average+0xf0, ramp its signed result over[1,20], then obtain original
quantized angle through0x6678f0, which multiplies0x5cb5d0's turns by360.
Ramp abs(angle*steering) over[1,16], multiply both ramps. For positive lateral
difference, first drive multiplier=1-0.5*correction, second=1-correction,
first tire multiplier=1+correction. Negative difference mirrors the pair.
This can intentionally reduce summed drive torque; it is not renormalized.

Finally0x68efa0 produces paired weights. A wheel receives added drive torque
only if **contact_load>0 and not locked**. A contacting wheel's existing
wheel+0xec tire factor is multiplied regardless of lock. Missing-contact
wheels receive neither torque nor tire-factor change. Their missing share is
**not transferred to the other wheel**. Existing drive torque+0xe0 is added
to, not replaced; original caller clearing must occur in its recovered order.

## Rust API and validation

`native_differential.rs::split(DifferentialInput)` ports the packet helper.
`allocate(TorqueAllocation,&mut[DifferentialWheel;4],angle_table)` ports the
complete finite-input allocation arithmetic in original ordinal order
[front0,front1,rear0,rear1]. It rejects nonfinite host inputs before mutation.
No physical side label is inferred from ordinal. Supply the original257-word
angle table already recovered by the tire subsystem, plus exact wheel/context
feedback fields; silently supplying guessed zero feedback would omit the
native countersteer behavior.

Seven Cargo tests pass, retained in `native-differential-tests.log`: unequal
speed LSD transfer, reverse/equal/opposite/zero speeds, missing-contact/forced
fallback, rear-only BMW torque with contact and lock gates, existing torque
accumulation, transient grip multiplication, symmetric countersteer behavior,
center differential and host validation. These are branch/algebraic regression
tests, not matched original driving measurements or a parity claim.
