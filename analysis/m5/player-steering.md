# Player steering continuation (0x69e820)

Original executable SHA-256:
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
`ghidra-steering-typed/` retains complete explicit-seed Ghidra 12.1.4 exports
for 0x69e820, 0x68e9e0, 0x68ec70, 0x6533b0, 0x653d10 and arithmetic helpers.
Reproduce using `tools/run_m5_steering_ghidra.py`; signatures are documented in
`tools/M5SteeringTyped.java`. ECX is Ghidra auto-this, not an extra stack argument.
Typed pseudocode still has reused-variable casts; assembly remains authoritative.

## Verified target and response

The player path is selected by 0x69e9e0 only when suspension+0xf4 exists and
its virtual +8 returns true. It invokes 0x69e820. The ordinary/nonplayer path
previously recovered is not sufficient evidence for the player's input filter.

0x69e820 reads previous angle in degrees at suspension+0x11c, subtracting 360
once if >=180. Its target is the 0x68e9e0 output times tires layout+0x48 times
context+0x8c (raw normalized steer), clamped to [-45,45]. In input mode zero,
the target is clamped to previous degrees +/-
`0x68ec70(context)*tires_scale*context_dt`. This is a rate limit, not the Rust
exponential interpolation with coefficient 9. Other modes bypass that rate limit.
It stores the resulting degrees at +0x11c. A positive transient blend at +0xf8
blends only the returned value toward raw input*60 degrees. Return units are
turns via multiplication by executable float 1/360.

Expected behavior when dependency-complete: angle changes at the recovered
input/speed/history-dependent rate; response has a finite slope rather than
an exponential tail. Full native input-dependent target replaces the arbitrary
`0.55/(1+speed*.035)` limit. Do not claim these outcomes merely from adding the
isolated kernel: all dependency scalar adapters below must first be provided.

`native_steering::player_steering` ports this top-level target/rate arithmetic,
accepting both helper outputs explicitly. It must not silently supply arbitrary
maximum/rate values. `response_rate` ports the final product in 0x68ec70.

## Helper dependencies

0x68e9e0 evaluates speed curve 0x8f8f30 (or 0x8f8f44 in mode 1;
mode 2 returns 45 directly). Context+0x48 supplies its local forward velocity
component: 0x69d4d0 copies/transforms the rigid-body velocity vector into that
context. The domain 0..160 must not be treated as km/h without additional units
evidence. Further factors use context+0x4c/+0x5c/+0x7c input fields, history mean
suspension+0x140, owner modifier through virtual+0xcc, transient+0x1a4 with
runtime curve 0x937888, rear wheel+0x118 values and previous limit+0x12c.
The latter wheel feedback and transient consumer adapters remain unresolved.

0x68ec70 computes `abs((raw_steer - suspension[+0x130])/dt)`, evaluates
0x8f8f80, and updates timed history at +0x16c through 0x653d10 using the native
clock 0x6e8de0. It multiplies speed curve 0x8f8f6c by 180, the updated mean
at suspension+0x178, and curve 0x8f8f94 evaluated at abs(history mean+0x140).
0x69e820 maps raw steer through curve 0x8f8ee0 and stores it at +0x130 only
**after** that rate calculation, then updates history+0x134 with the mapped input.
Do not substitute raw previous steer for the mapped previous input.

Constructor 0x6b1bb0 loads ECX=suspension+0x11c before calling 0x69d900.
The latter constructs history at relative+0x18 (suspension+0x134) with
`0x65c5a0(0.55,60)`, and relative+0x50 (+0x16c) with `(0.15,60)`.
0x65c5a0 rounds window*sample_rate using +0.5 then integer conversion,
yielding capacities 33 and 9. 0x653d10 maintains a ring, running sum,
sample count and timestamps, expires samples when age strictly exceeds the
window, and writes sum/count. The native clock origin and zero-initialized
timestamp behavior must be preserved; no generic exponential
filter is equivalent. `ghidra-steering-history/` retains constructor and
variable-pair interpolation exports; bounded objdump independently corroborates
initialization in `steering-history-init-objdump.txt` and helper arithmetic in
`steering-helper-objdump.txt`.

## Curve recovery and tests

`steering-curves.json` retains original executable count, lower/upper bounds,
stored interpolation scale, and float samples for all seven static steering
curves. These use uniform-table helper 0x6533b0, whose arithmetic differs in
form from the engine's interpolation and is ported separately as `lookup`.
Its stored scale is authoritative; do not rebuild it from rounded decimal bounds.
The speed-limit samples begin 40/20/10/5.5/4.5/3.25/2.9 degrees, replacing
the existing controller's chosen rational speed limit only once feedback is wired.

Eight standalone Rust tests pass: endpoint/interior lookup, native 2.7-degree
per-tick rate limit for specified dependencies, input mode bypass, +/-45 target
clamp, returned-only transient blending, response-factor arithmetic, strict history expiry, zero-valued samples, ring overwrite and dependency-ordered player response.
Retained result: `native-steering-tests.log`. These are arithmetic regressions,
not matched original-game steering response measurements. No active vehicle
integration is performed by this isolated file, and original parity remains open.


## Timed history and actual context adapter

`TimedHistory` now ports 0x653d10 together with 0x65c5a0 capacity arithmetic
and the steering use of reset 0x653ca0(0). The latter zeros both arrays, count,
indices and mean. The native empty-slot test is value==0 AND timestamp==0;
expiry removes a sample only when its timestamp is positive. These edge rules
are retained. Clock monotonicity and finite input checks are host policy;
invalid input does not modify state. Capacity is byte-sized, matching the native
object, and expiration receives a bounded convergence guard for malformed state.
Independent reset assembly is retained in `steering-history-reset-objdump.txt`.

`PlayerSteeringHistory::step` closes the ordinary response adapter: it derives
the rate curve from raw input minus **previous mapped input** divided by dt,
updates the .15-second history, computes response using the native speed and
history curves, invokes the original rate-limit kernel, then stores mapped input
and updates the .55-second input history. Native static curves are copied from
`steering-curves.json`, with original stored scales. Other input modes skip the
rate history/mapping as in native 0x69e820. No arbitrary smoothing constant remains
inside this response adapter.

The caller must provide positive context dt, monotonic **absolute seconds**
corresponding to 0x6e8de0, normalized raw input, local forward velocity
(context+0x48, not speed magnitude or km/h), tire scale, native input mode and
transient blend. It must additionally supply the true output of 0x68e9e0 as
`maximum_degrees`. That target helper remains the gating dependency because
it consumes rear wheel feedback+0x118, owner modifier and transient controls;
feeding a speed-only substitute must remain explicitly provisional. Vehicle
respawn/reset must reconstruct both histories and previous degrees/input,
matching 0x68df60. A first control step at arbitrary time zero preserves native
zero-timestamp sentinel behavior but is not a matched original launch state.

## Dependency closure and playable integration (2026-10-14)

The active native path now invokes `PlayerSteeringHistory::step_context`, which
implements68e9e0 before69e820/68ec70. The previous arbitrary rational target and
9/sec exponential filter remain only in the unconfigured legacy vehicle path.
The native result in turns feeds the existing verified68d6a0 rational per-wheel
split, then its radians feed wheel direction vectors. Body/suspension/tire
algorithms and Rockport residency boundaries are unchanged by this component.

Verified dependencies formerly blocking68e9e0 are now available:

- Rear wheel+118 is the actual native tire `slip_angle` in **turns**.
  68eb65..68eb87 multiplies by360 before comparing degrees. Positive raw steer
  uses rear wheel ordinal3 when its slip angle is positive; negative raw steer
  uses the negated angle of rear ordinal2 when that angle is negative.
- All speed-curve inputs are **signed local forward velocity in metres/second**,
  context48, not absolute velocity, speed magnitude or km/h. Default curve8f8f30,
  alternate8f8f44 and response8f8f6c use the original stored scale0.0562499985.
- Target input factor is `1-((throttle+1)-(handbrake+brake)*.5)*.5`.
  The speed response curve multiplies it by direct executable gain8f8ab4
  (=1.4500000476837158), adds1 and multiplies the speed-dependent maximum.
  Curve8f8f58 then scales by the magnitude of the **previous** .55-second
  mapped-input mean. Owner packet firstfloat scales by1+value*.2 when present;
  the ordinary host explicitly supplies the native absent-packet branch.
- Reset68df60 initializes previous maximum12c=45 degrees. Where neither rear
  angle branch applies and abs(previous history mean)>=.5,68ec18..68ec3f holds
  at least that previous maximum: it subtractsdt times original zero. The final
  cap is45. Mode2 returns45 early and does not update previous maximum.
- Reset68df60 initializes transient1a4=0. Ordinary6b1dd0 subtractsdt and clamps
  tozero. The host implements no external transient trigger and supplies that
  exact ordinary state, plus controller-dependent f8 blend0. The helper rejects
  an active1a4 branch unless the original runtime937888 curve output is supplied;
  that event/curve dependency has not been silently substituted.

The loader reads tire scale from original tires layout48 (BMW.9), target gain
from8f8ab4 and transient speed scale from8ab240 (=.018798204138875008). These
are original asset/executable inputs, not steering tuning constants. As a
sanity check, with full throttle and no prior history/rear feedback the default
target helper returns40 degrees at zero forward speed and3.875 degrees at
80m/s; tire scale is applied by the next kernel. Sustained-input history and rear
slip can retain/increase that limit, so this is not merely a speed-only table.

### Explicit raw input boundary

6717f0 proves component34 is owner+2c, whose derived entity interface is8aa940.
Slot20 is686a20, loading entity+58 =owner84 controller pointer.69e820 initializes
input mode0, overriding it only through a non-null controller's3c interface,
enabled virtual+c and mode virtual+10. The Rust host has no such original
controller object; its normalized keyboard/controller input therefore uses the
verified **absent-controller fallback mode0** explicitly. This does not claim
that the original game's keyboard device chain has been reconstructed.

Suspension constructor6b1bb0 queries403770 into f4. Its original player interface
registration is retained in `player-interface-registration-assembly.txt`, binding
table89293c; slot8 is435240. That getter requires cleared interface byte+8 and
407ff0 false. The ordinary player constructor clears the byte. The remaining
original owner/controller/device lifecycle is outside the normalized host input
boundary. `player-steering-interface-gate.txt`,
`player-steering-interface-owner.txt` and `player-steering-owner-controller.txt`
retain the bounded native instructions rather than naming an inferred device.

### Order and reproducible checks

Bounded Ghidra exports `ghidra-player-steering-closure` include68df60,6aa020,
69d120,68d460 and6a8f40. At6aa06f the original invokes69e9e0, then at6aa077
6a9b40. The playable update similarly computes steering after body integration
and local velocity, using **prior** rear tire angles before the next tire update.
The target and response consume the old input-history mean; mapped input is
pushed once afterward. Rear assist now shares that updated mean rather than
maintaining a duplicate independently pushed ring.

Eleven standalone tests pass, including full-context first-tick finite rate,
signed-speed curve inputs, exact rear wheel/sign selection and turns-to-degrees,
previous maximum45 reset/hold, mode2 no-write bypass, unsupported transient
rejection and a single update of each native history. `cargo check -p nfsmw-drive`
and vehicle Clippy with all targets and warnings denied pass. Original-asset
low/mid/high steering pulse traces are separate controlled Rust regression data;
matched original-game response measurements are still required for parity.

### Further bounded controller-mode closure

`player-controller-setter-670820.txt` proves the entity controller binding:
670820 queries interface6200d0 from the assigned actor and stores it at entity58
(owner84). Registration traces preserve two derived bindings:6fca30 installs
6200d0 table8b0b10, its subclass6fcc90 installs8b0bd0, and6faca0 installs8b0c80.
The first two tables'3c slot is6e9b70, returning interface10 =object5c.
6fca30 initializes object5c tozero.8b0c80's3c is6f9390, a constant-null getter.
Therefore default initialized controller state also follows69e820 mode0; this
does not establish that every later device/script binding keeps the pointerzero.
The later override object's enabled+c and mode+10 are still unresolved and no
keyboard/device name has been assigned to them based only on steering feel.

`input-player-registration.txt` independently maps original `InputPlayer` string
8aa27c through initializer8883e0 to factory6b8c20 and constructor6b6790.
The constructor and actor-controller registrations are distinct relationships;
their interfaces must not be conflated. A possible ENISSteering effect was also
bounded and retained as exploratory evidence, but its relationship to the mode
override has **not** been established and is not used by the Rust integration.

The verified mode0 target can produce **larger**, rather than smaller, coasting
angles than the previous host formula, particularly after sustained-input
history. Neither smaller angles nor the subjective feel is a valid criterion
for choosing mode1 or changing recovered constants. The corrected low/mid/high
scenario design must apply the pulse immediately at its requested starting
speed; a long coast before a pulse no longer measures that initial speed.
