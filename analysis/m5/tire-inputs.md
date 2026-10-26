# Native tire input closure: surface and wheel initialization

Target SHA-256 remains
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
Static focused exports are retained in `ghidra-surface-inputs/` and
`ghidra-surface-fallback/`; bounded independent assembly in
`wheel-contact-base-objdump.txt` and `surface-fallback-init-objdump.txt`.

## Contact-selected surface layout and original fallback

Wheel+a4 is the +8 layout pointer of its attribute wrapper at +9c.
Constructor 0x671330 initializes this wrapper from global 0x988e84.
Contact query 0x671530 reads the material collection at wheel+0x38, constructs
a temporary surface wrapper through 0x6e9660 and passes it to 0x66a4b0.
0x6e9660 uses fallback collection 0x988e18 when lookup produced no collection.
0x66a4b0 rebinds wheel+9c through 0x45a760 when wheel+b0 hold timer <=0,
then sets that timer from incoming surface layout+f4. While the timer is positive,
it only refreshes the timer when the incoming collection equals the current one.
0x66a460 decrements the timer; it is not wheel angular integration.

The original fallback is now identified independently of runtime zero snapshots.
Initializer **0x6e9790** calls 0x455fd0 with class **0xfb111fef** and collection
key **0x90a4d09a**, stores the returned collection in **0x988e18**, and binds
the wrapper **0x988e80** through 0x45a760. Its +4 collection is **0x988e84**.
Therefore both fallback globals reference this same original collection after
successful asset initialization. A separate lookup of literal `unknown` at
0x8b0478 populates 0x988e14; do not conflate it with the fallback collection.
0x455fd0 performs class/collection lookup, and 0x45a760 sets wrapper+8 to
collection+0x18's layout pointer; full exports retain this dependency chain.

`surface-attribute-records.json` records hash-bound VPAK relocation results.
The native fallback collection has record file offset **0x7caf0**, layout file
offset **0x52f10** in original attributes.bin (SHA-256
`3d0362f2c052b2f93576852f504cb7806b14eefbf83b8531d45dc1d430ec6337`).
Its fields are:

| Layout offset | Native consumer | Original fallback value |
|---|---|---|
| +0xe4 | Spin damping in loaded/unloaded wheel | 1 |
| +0xec | Longitudinal surface force factor | 1 |
| +0xf0 | Lateral surface force factor | 1 |
| +0xf4 | Surface hold timer | 0 |

These ones are recovered asset values, not invented defaults. An explicit
missing-material adapter can select this native fallback profile. It still
cannot claim render-triangle materials correspond to original collision material
collections. Asphalt and concrete profiles also produce 1/1/1; grass produces
6/0.7/0.6. Their record/layout provenance is retained for future contact-key wiring.
Runtime `runtime-surface-globals.json` observed zero fallback pointers in an
early session, so it provides no loaded profile measurement and does not override
the static initializer's collection identity.

## BMW axle parameter inputs

BMWM3GTRE46 tire layout file 0x22180; brake layout file 0x24434, from the existing
hash-matched `../m3/native-attribute-records.json`. Wheel ordinal>>1 selects axle.

| Native input | Front | Rear | Consumer offset |
|---|---:|---:|---|
| Brake torque source | 475 | 600 | brakes+8+axle*4 |
| Brake lock factor | 1 | 3 | brakes+axle*4 |
| Handbrake torque source | 925 | 925 | brakes+0x10 |
| Lateral coefficient | 1.175 | 1.225 | tires+0x18+axle*4 |
| Sliding coefficient | 2 | 2 | tires+0x20+axle*4 |
| Grip coefficient | 2.2 | 2.3 | tires+0x38+axle*4 |

Native consumers 0x69da90/0x68e090/0x68e220 establish arithmetic use; coefficient
names remain inferred. `native_tire_inputs::tire_params` reads these exact checked
layout offsets. It does not read arbitrary adjacent words as named fields.

## Wheel state and per-step reset

0x69d970 initializes wheel radius=max(supplied radius, global0x890cd4), ordinal,
axle, zero input/torque/speed/load/force/history values and these nonzero scalars:
lateral multiplier e8=1, friction ec=1, grip ratio110=1, lateral grip11c=1,
longitudinal grip120=1, slip threshold124=.5, curve multiplier128=1,
capacity multiplier12c=1, spin-direction138=1. Constructor does not imply these
remain constant during updates.

0x68dfe0 clears current drive/brake torque e0/e4 and lateral/longitudinal forces,
sets both grip modifiers11c/120 and capacity12c to1, and copies four caller
arguments to slip threshold124, curve multiplier128, friction ec and lateral
coupling13c. It preserves angular speed, previous load, grip ratio and slip
history. `initialize_wheel` and `begin_wheel_step` port these exact assignments.

The four reset arguments are not interchangeable defaults: 0x6b1dd0 supplies
the speed-normalized slip threshold, curve output from0x68d5f0, friction output
from0x68d640 plus owner modifier, and transient blend-derived lateral coupling.
Both scalar helpers depend on vehicle mode and speed via original executable
tables0x8f8e08/0x8f8df4; full exports retain their native branches. They remain
caller responsibilities until those context modes are represented in gameplay.
0x6a9b40 subsequently modifies brake/handbrake inputs, e8/ec, grip11c/120,
damage/owner factors and rear grip behavior. It must not be skipped while
describing these constructor values as the full active tire state.

## Global reader and drivetrain limits

`globals_from_reader` maps each `TireGlobals` field to its source VA, requiring
the caller's checked executable-mapped reader. It requires **initialized** speed
threshold0x938298 and integer lateral multiplier[0x8f8aa8]+8 explicitly;
on-disk values for these do not supply active parameters. The original runtime
snapshot documents0.4470300078392029 and1 for its observed initialized session.
All other values read are executable defaults; runtime modifications outside
that snapshot remain unmeasured.

0x68f0d0 obtains engine output through suspension+f0 virtual+0x20. When
transmission third differential sample(+0x3c) <=0 it sets axle weights to
`transmission+0x70` and `1-that`. Race BMW+0x70=0, so front axle gets0 and rear1.
Within each axle it invokes0x68efa0 using differential sample transmission+0x34
or+0x38 (both0.8), wheel angular speeds/contact flags and control state.
It only accumulates torque into contacted, unlocked wheels, and also modifies
friction. The full differential helper and assistance branches remain open.
Thus a quarter of engine output assigned indiscriminately to all four wheels is
not original BMW drive torque allocation, and an equal rear split is only a
symmetry case until0x68efa0 is recovered.

Validation: `tire-inputs-tests.log` retains nine passing tests: five existing
tire kernels and four input adapters covering exact axle reads, malformed layout
rejection, preserved/reset wheel state, surface fields and required initialized
global inputs. The standalone harness is `tire-inputs-test-harness.rs`; no active
lib wiring or driving-parity claim is made by this helper module.

## Per-step modifier API (dependency closure)

`wheel_step_modifiers(WheelStepContext)` now supplies the four arguments for
`begin_wheel_step`, using exact recovered arrays from `wheel-step-curves.json`.
Context speed magnitude+bc is normalized/clamped by0x401ae0 against0..37.997550964.
0x68d5f0 evaluates curve8f8e08 then multiplies1.2, except context+c8==1 returns3.
0x68d640 evaluates8f8df4 then multiplies1.1, except+c8==1 returns1.1; context+cc==0
replaces this with2. Owner virtual+28, ifpositive andcontext+c4 bit0clear,
adds owner*.25. Slipthreshold is .5+clamp((speed-10)/61,0,1), except+cc==0
sets71. Lateralcoupling is suspension+f8*.85+.15. The special mode integers
remain explicit API fields rather than assumptions based on vehicle identity.
At speed0, ordinary c8!=1/cc!=0 produces curve.9996, friction.9999,
slipthreshold.5 and lateralcoupling.15 with zero transient/owner effects.

Nine standalone tests now pass, including the helper mode branches, flags and
owner effect, retained in `tire-inputs-tests.log`. All curve interpolation uses
the existing native_tire kernel's f32 arithmetic; exact x87 bit parity remains
unverified.

Full0x6a9b40 brake/handbrake modulation remains a separate dependency. Assembly
at6a9bd2..6a9c2e confirms base front/rear service inputs equal context+5c times
(1 +/- owner[+8]*.5), preserving unchanged inputs when owner interface is absent.
Front handbrake iszero; rear starts fromcontext+7c, with additional control
branches and rear grip helper68ef10. Concurrent throttle/brake, driven axle and
steering can select a different brake-input branch. Therefore the base axle
inputs alone must not be advertised as complete original brake modulation.
