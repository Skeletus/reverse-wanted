# M5 rigid-body dependency investigation

Static evidence targets executable SHA-256
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
Exports in `ghidra-rigidbody` retain pseudocode, assembly and bounded references.
They were produced with `tools/run_m5_ghidra.py --project m5-rigidbody
--output ghidra-rigidbody SEEDS`; no connector calls or whole-program analysis
were used for this pass. Seed discovery by raw pointer search is only a lead;
decoded registration and call instructions establish the relationships below.

## Registered rigid-body implementations

`RigidBody` at 0x8aaa10 is hashed by registration entry 0x887e80. Assembly writes
factory 0x6b7610 into registration node 0x938268. The factory validates the
0xa6b47fac initialization packet, allocates 0x130 bytes and calls 0x6b59f0.
`SimpleRigidBody` at 0x8aa4cc is separately registered at 0x887ec0 with factory
0x6b79c0, which allocates 0x64 bytes and calls 0x6b6010. These names identify
two different implementations; their force/integration behavior cannot be
interchanged because both expose similar virtual interfaces.

Constructor 0x6b59f0 establishes these interface subobjects:

| Object offset | Vtable | Slot +0x84 | Slot +0x88 |
|---|---|---|---|
| +0x50 | 0x8ac4a0 | 0x671040 | 0x671080 |
| +0x48 | 0x8ac390 | 0x697620 | 0x6977f0 |

The primary component vtable is 0x8ac448. Its slot +0x38 is 0x6982a0; this
candidate was subsequently rejected as the physics integrator: it populates
a contact/collision packet, with no timestep integration arithmetic.
The force interface held by SuspensionRacer still needs a decoded query-to-
interface mapping; vtable slot numbers alone are insufficient.

## State initialization

0x6b59f0 calls 0x6a6440 at object+0x78, then accesses state via a double
indirection from that field. Constructor writes initialization mass scalar
to state+0x2c and its reciprocal to state+0x3c. It writes three-element packet
vectors to state+0x10, +0x30 and +0x40; semantic identification of all of these
vectors requires getter/consumer assembly. Accumulators at state+0x50 and
+0x60 are cleared. The state includes a 4x4 matrix at +0x70. Object+0xe0,
+0xe4 and +0xe8 receive each initialization packet+0x28 vector component
clamped to a minimum of executable float 0.001. Its later use by 0x6a6e30
as collision geometry argues for bounds, not inertia. The initially suspected
inertia setter 0x696d90 is actually a matrix/orientation setter: it copies
16 words to state+0x70, initializes the homogeneous matrix row and updates
derived data through 0x5d06a0/0x486bd0. This negative evidence prevents
mistaking the orientation packet for an inertia tensor.

0x6a6440 allocates from 64 state slots with stride 0xb0, using table 0x9383b0,
default pool base 0x9386c8 and optional redirected base 0x9383a8. 0x6959d0 is
a closely related allocation helper; it is not the integrator. 0x6a6e30
selects/creates collision geometry, not integration.

## Force application kernels

0x697620 takes two vectors. Unless state+0x5d is 2, it ORs state+0x1c with
0x40, clears state+0x5d, calls wake helper 0x697050, and adds the vectors
componentwise to state+0x50 and +0x60. No mass, inverse inertia or timestep
factor is applied in this routine. 0x697050 clears flag bit 1 and conditionally
emits an event through the owner interface; that callback is not emulated.

0x6977f0 has the same gate and wake behavior. It transforms object+0xf0 by
state matrix+0x70 through 0x401670, adds state position+0x10, and subtracts
that result from its second vector argument. This is consistent with a world
application point minus world center of mass. It adds the first vector to
state+0x50 and the explicit cross product `lever_arm × force` to state+0x60.
The resulting three torque components spill to f32 before accumulation.
By contrast, 0x671040 and 0x671080 directly replace the +0x50 and +0x60
vectors. Confusing the two interfaces would discard forces or double them.

`crates/nfsmw-vehicle/src/native_rigidbody.rs` ports only the post-gate vector
arithmetic, with lever arm supplied in the original world basis. Four standalone
Rust accumulation tests pass (direct accumulation, cross-product signs, equal/opposite force
couple, and force through COM). It is deliberately unregistered in `lib.rs`
until the integration dependencies are recovered. Reproduce with `rustc --test
crates/nfsmw-vehicle/src/native_rigidbody.rs -o OUTPUT_EXE`, then run OUTPUT_EXE.

## Observed owner initialization, with reachability caveat

0x688660 references all three names `RigidBody`, `RBSmackable` and
`SimpleRigidBody`, selected through packet flags and owner+0x111. This owner
has not been proven to be the playable BMW owner. Its arithmetic is useful
dependency evidence but must not be installed as BMW initialization yet.

At 0x6888e0..0x688986 it decodes three signed 16-bit bound components from a
packet pointer at +0x10/+0x12/+0x14, multiplies by executable float
0x890d60 (0.0010000000474974513), and floors each component at 0x8916cc
(0.02500000037252903). Denote those components `h0,h1,h2`.
0x6889c1..0x688a6a builds squared doubled components and combines them in
the ordinary cuboid pattern, but explicitly **doubles** each final inertia:

```
q0=(2*h0)^2; q1=(2*h1)^2; q2=(2*h2)^2;
I0=2*(q1+q2)*0.0833333358168602*mass;
I1=2*(q0+q2)*0.0833333358168602*mass;
I2=2*(q0+q1)*0.0833333358168602*mass;
```

The coefficient is float 0x8a939c. Actual assembly has f32 spills between
operations; the notation does not promise bit-identical x87 behavior.
Attribute hash 0xfb19212f optionally supplies three multipliers; only strictly
positive components multiply the corresponding inertia. No multiplier is
assumed to exist for the BMW.

Mass for this owner comes from a layout pointer at owner+0xd8, offset +0x14.
The layout class was not established. This does **not** prove that the BMW's
raw pvehicle-layout +0x38 scalar 1300 is mass. That earlier candidate remains
unresolved until the actual BMW initialization consumer is traced.

## Integration gate

0x6b93c0 is a verified separate rigid-body registry pass, distinct from the
Physics owner/component traversal recovered earlier. It traverses list head
0x9382ec (node offset object+0x70), invokes each body's primary vtable+0x2c,
calls 0x6b7900, processes two global pointers 0x9383a0/0x9383a4 through
0x6a61c0, calls 0x6b4fa0 with callback address 0x6998c0, then traverses again
invoking primary+0x30 before 0x48c910. RigidBody's primary slots point to
0x6a7050 and 0x6bb770. Their exact relationship to the component dispatcher
and externally supplied timestep still needs callers/assembly. Its pre-callback
0x6a7050 calls 0x6978f0 with the supplied scalar, **before** clearing both
force/torque accumulators. After clearing, when state+0x5d is zero and flag
bit 1 is clear, it seeds state force Y (+0x54) with mass (state+0x2c) times
attribute+0xf0. Y is consequently the vertical gravity axis in this path.
This delayed clearing/seeding order must be preserved by an active port.
Post-callback 0x6bb770 calls 0x699a90, optionally 0x6bb4d0 with the supplied
scalar and 0x6972d0 before sleep-state evaluation. 0x6a61c0 sorts broadphase
lists and 0x6b4fa0 scans overlapping pairs; neither is a numerical integrator.
0x69a5d0,
another registry traversal, performs broadphase candidate selection using
swept relative motion and collision bounds; it is not the force integrator.
0x6b7720 is destruction and unregisters the body; do not treat its vtable
writes as a second initialization/update path.

No conventional Euler integrator, bicycle yaw law or guessed yaw inertia is
introduced by this investigation. To replace active kinematic yaw, establish
the suspension-held interface, its accumulation semantics and units, the
state integrator and its timestep/clearing order, the BMW packet mass/inertia
provenance and the local/world coordinate transform. Original runtime
measurements remain absent, so neither this evidence nor kernel regression
tests can establish original handling parity.

## Recovered rigid-body integrator

The last dependency pass establishes **0x6978f0 as the original integrator**.
It resolves the pooled layout: quaternion +0x00, position +0x10, linear
velocity +0x20, angular velocity +0x30, inverse mass +0x3c, force +0x50,
torque +0x60, orientation matrix +0x70. State+0x5d nonzero clears both
velocity vectors and returns. Awake arithmetic is ordered as follows:

1. Transform object-local COM offset at object+0xf0 by the existing matrix,
   saving its old world-relative offset (0x69791f..0x697935).
2. `velocity += dt * inverse_mass * force`, with f32 component stores
   (0x69793a..0x697969).
3. Scale torque in place by dt (0x69796c..0x697985).
4. `position += dt * updated_velocity` (0x697988..0x6979ac).
5. Transform the scaled torque by object matrix+0x90 through 0x401670, then
   add to angular velocity (0x6979af..0x6979ce). This matrix's constructor
   and update helper 0x486bd0 still need internal recovery; its role as world
   inverse inertia is inferred from this consumption, not assumed as a formula.
6. Clamp each linear velocity component to executable constants -300 / +300
   (0x8ab380/0x8aabf4), each angular component to -30 / +30
   (0x8ab37c/0x8aae68). These are component limits, not vector-magnitude limits.
7. Build `[dt*angular_velocity,0]`, call quaternion multiplication helper
   0x4866c0 with the existing quaternion; add native coefficient 0.5
   (0x8933d4) times the returned quaternion and normalize its four components.
   Operand order/handedness requires helper assembly before a Rust full port.
8. Rebuild orientation matrix through 0x5ca910, update matrix+0x90 through
   0x486bd0, retransform COM offset and correct position by old minus new
   world-relative offset. The decompiler tail confuses saved stack arguments;
   do not translate that pseudocode literally.

This is observed semi-implicit linear integration, but the **position update
occurs before velocity clamping**. `integrate_native_linear_segment` ports
that exact bounded segment in `native_rigidbody.rs`. Two additional tests
check updated-velocity advancement and pre-clamp position advancement;
all six standalone tests pass. It is not a full rigid-body replacement.
Frame identity (world axes and orientation multiplication), matrix helpers,
actual BMW initialization and matched original measurements remain gates.

## Angular dependency closure and bounded full port

The subsequent focused pass recovers all four mathematical helpers required
by 0x6978f0, plus the two helpers called by 0x486bd0:

| Native helper | Verified operation |
|---|---|
| 0x401670 | `out[j]=v[0]*M[j]+v[1]*M[4+j]+v[2]*M[8+j]`, j=0..2; no translation |
| 0x4866c0 | x,y,z,w quaternion product with **second argument times first argument** in standard Hamilton notation |
| 0x5ca910 | row-vector orientation matrix; M[1]=2xy+2wz, M[4]=2xy-2wz |
| 0x4665b0 | 4x4 transpose, including an alias-safe branch |
| 0x5cab00 | ordinary row-major A*B, alias-safe temporary result |
| 0x486bd0 | `transpose(R) * D * R`, where D diagonal component is `1/I` only when I > float 0x8953f4, otherwise I itself |

0x8953f4 is 9.999999974752427e-7. Zero and negative inertia inputs are
**not** silently assigned a conventional reciprocal by this routine. The
existing constructor's packet+0x24 vector stored at state+0x40 is thereby
identified as the body-frame inertia diagonal. World inverse inertia is the
derived matrix at object+0x90. A positive Y-axis quaternion rotation maps
forward Z toward positive X under the native vector transform. The native
quaternion derivative is `omega_quaternion * current_quaternion`; swapping
operands changes signs when rotations do not commute.

`NativeRigidBody::integrate` now ports the complete bounded 0x6978f0 sequence,
including the non-awake gate, native matrix/quaternion helpers, component
clamps and old-minus-new COM offset correction. It leaves force clearing,
gravity seeding, sleep/wake events and collision response to the original
caller's ordering. This is a full port of this **one routine**, not a complete
playable physics system. It uses f64 intermediates and native f32 storage
boundaries where explicitly represented, without claiming exact x87 rounding.
Eleven standalone tests pass. New cases distinguish quaternion operand order,
matrix transform handedness, rotated anisotropic inertia and the tiny-inertia
branch, world COM preservation under torque, normalized quaternion and the
sleeping gate. Neither this code nor these algebraic tests establish original
handling parity; original-game matched measurements are still required.

Mass investigation recovered class-bound pvehicle lookup helpers 0x6962f0 and
0x6a5280, both explicitly using class hash 0x4a97ec8f. They do not consume
layout+0x38 themselves. Owner creation/packet construction remains a separate
trace; raw scalar 1300 is not promoted to verified BMW mass by these helpers.

### Racer initialization and inertia consumer

The corrected owner initialization entry is 0x685240 (0x6851d0 is a short
deactivation function and must not be used as its entry). It reads mass
from owner+0xd8 layout+0x38 at 0x685308..0x68530e. It decodes signed
16-bit model half-extents from owner+0x178 +0x10/+0x12/+0x14, scaled by
float 0x890d60 = 0.001. It passes output, mass, three half-extents and the
same layout pointer to 0x6e8f50 at 0x685332, then passes mass and returned
inertia in the 0xa6b47fac rigid-body initialization packet to component
factory 0x684bb0 at 0x685440. Component configuration is looked up through
0x67f0d0; the exact selected factory requires that configuration's runtime
or asset identity, not an assumption based on interface hash.

0x6e8f50 directly consumes layout+0/+4/+8 as per-axis inertia multipliers:

```
q0=(2*h0)^2; q1=(2*h1)^2; q2=(2*h2)^2;
I0=(q1+q2)*float(1/12)*mass*layout[0];
I1=(q0+q2)*float(1/12)*mass*layout[1];
I2=(q0+q1)*float(1/12)*mass*layout[2];
```

Unlike the earlier generic-prop constructor, this path does **not** double
the result. `native_racer_inertia` ports this helper, with a synthetic
dimension test that specifically distinguishes the doubling and applies
different axis multipliers. All twelve standalone rigid-body tests pass.
The existing BMW pvehicle record has +0/+4/+8 = 1/2/1 and +0x38 =1300,
matching the newly recovered consumers. Establishing that this owner's
incoming attribute wrapper is exactly pvehicle, and identifying the BMW
model bounds and selected component factory, remain final provenance gates.
Owner constructor 0x689020 installs the supplied attribute wrapper at
owner+0xd0 (its layout at +0xd8) and invokes 0x685240 at 0x6894b6;
0x6863b0 also invokes the same initializer during pose/reset processing.

### BMW mass provenance closed

The final factory pass closes the attribute-class gate above:

1. 0x689820 constructs a local wrapper through 0x4e4ea0 at 0x6898bc.
   0x4e4ea0 explicitly passes class hash **0x4a97ec8f (pvehicle)** to
   attribute lookup 0x455fd0 at 0x4e4ec8..0x4e4ed1.
2. Let B be the factory stack pointer before its three pushes at 0x689893.
   `LEA ECX,[ESP+0x20]` at 0x68989f resolves wrapper location B+0x14.
   The wrapper has returned to that frame position when constructor arguments
   are assembled. After seven pushes, `LEA EDX,[ESP+0x30]` at 0x689be7
   resolves the same B+0x14. It is passed as constructor argument two at
   0x689beb; 0x689bef calls 0x689020.
3. 0x689020 loads that argument at 0x6890f1, invokes 0x403c30 at owner+0xd0
   (0x689102..0x689154), copying the pvehicle wrapper. Layout is owner+0xd8.
4. 0x68530e consumes its +0x38 field as packet mass; 0x6e8f50 consumes its
   +0/+4/+8 as inertia scales. 0x6b59f0 consumes packet mass into state+0x2c
   and reciprocal into state+0x3c. No conventional formula was substituted.

Therefore **BMWM3GTRE46 pvehicle mass 1300 and inertia scales [1,2,1] are
verified original parameters**, superseding the earlier unresolved status.
The matching asset record is retained in `../m3/native-attribute-records.json`
(pvehicle layout file offset 0x2eb00). Numeric BMW inertia still requires the
native model half-extents from owner+0x178; visual guesses or arbitrary
chassis dimensions must not fill that dependency.

The model-bound pointer at owner+0x178 comes from an incoming constructor
argument, rather than a chassis wheelbase/track field. Do not confuse it
with the nearby dynamic attribute hash 0x0ef6ddf2: constructor assembly
0x689393..0x689396 stores that attribute's result+8 at owner+0x118, **not**
+0x178. This bounded pass does not resolve the BMW model argument's final
asset/runtime pointer, so no numerical BMW bound dimensions are supplied.

The explicit seed 0x686a00 recovered only an unrelated getter of object+0x54;
it supplies no mass evidence. 0x6895a0 was also rejected as the racer factory:
it leads to generic prop constructor 0x688660. Its export is retained so
future work does not conflate it with the verified racer factory 0x689820.

## BMW collision bounds and initial COM closed

`bmw-rigidbody-parameters.json` retains source hashes, byte offsets and numeric
values. GLOBAL/GLOBALB.BUN SHA-256 is
`a5c9a3d5365117637ab815fb16a28dfc65d6e44857b008fded219f298052e58c`.
The BMW pvehicle layout+0x18 key is 0xcae3e635. Its unique matching collision
child 0x3b901 is at file+0x234090 inside parent 0x8003b900 at +0x22d008.
Aligned payload starts +0x2340a0 and contains key/count (10). First model
record is payload+0x10 = +0x2340b0. Its +0x10/+0x12/+0x14 signed shorts
are **938, 621, 2284**. Native scale produces half-extents approximately
**[0.938, 0.621, 2.284]**, and recovered racer inertia with mass1300,
axis scales1/2/1 is approximately **[2427.66235, 5283.63428, 548.37689]**.

This asset-to-consumer mapping is decoded, not based on visual dimensions:
0x687240 accepts parent8003b900, creates0x6870e0 and registers table92c5b8.
0x6870e0 walks children and aligns each payload with `(child+0x17)&~15`,
indexes its key/pointer pair, and calls0x66a7d0 for relocation. That helper
preserves ECX (aligned payload pointer), updates model record links at stride
0x30 and does not change the first record's half-extents. 0x681340 returns the
indexed pointer by key; 0x689820 selects its first record at returned+0x10
and passes it through0x689020 to owner+0x178.0x685240 consumes the shorts.

Initial BMW local COM is **[0,0,0]**. 0x6b59f0 obtains rigidbodyspecs through
0x674c40/0x674d20 (wrapper at body+0x7c, layout body+0x84), then copies
layout+0x90/+0x94/+0x98 into body+0xf0 at0x6b5e1f..0x6b5e43. 0x674d20
explicitly binds class0x7c90bb38. Static initializer0x887e40 hashes literal
`rigidbodyspecs` (0x8add44) into0x93b2c8, the field queried by0x674c40.
BMW pvehicle record's parent is `racers` (hash0xa6abc921), with no own
rigidbodyspecs override. pvehicle/racers references rigidbodyspecs/racers;
that merged layout at attributes file+0x119e0 has the zero COM triple at+0x90.
This is initialization evidence; later COM modification is a separate consumer.

`crates/nfsmw-drive/src/native_body_profile.rs` checks this BMW inheritance and
reference chain using VPAK relocations and the shared generic record-layout
reader, parses bounded collision containers and rejects missing, duplicate,
truncated, zero-count and invalid extent inputs. The opt-in original asset test
passes, including zero-count/negative-half-extent mutations. Two profile tests
and thirteen native rigid-body tests pass; logs are retained in
`native-body-profile-tests.log` and `native-rigidbody-tests.log`.

### Wheel rest height and basis adapter requirements

0x69e290 asks owner interface+0x54 for rigid-body interface, then its+0x4c
fills three half-extents (target0x670e30 reads body+0xe0). At0x69e395,
`POP EDI` shifts ESP by4. Consequently0x69e3cc's load `[ESP+0x50]`
reads the **second** returned component, negates it, and assigns every wheel's
localY (+0x70) to **-half-height**, BMW approximately-0.621. Its decompiler
incorrectly labels this as the first component. This is a rest/contact anchor,
not the rendered wheel center; no radius subtraction occurs in this constructor.
X anchors are ±half adjusted front/rear track; frontZ is chassis+0x64 and
rearZ=frontZ-wheelbase. Native steering vectors are[sin(angle),0,cos(angle)].

An active adapter must preserve these anchor and force lever arms, the world
COM correction and quaternion operand order. Mapping native+Z forward to the
existing Rust-Z forward by a proper180° Y rotation flips localX too; physical
left/right wheel mapping must therefore be explicit and verified. Do not infer
wheel side purely from its ordinal or from collision bounds. A reflected basis
instead requires the corresponding axial-vector/quaternion sign conversion;
mixing polar and axial transforms silently reverses yaw torque.

## Owner interface refresh dependency

Racer primary vtable0x8aa9d8 slot+0x10 points0x67eed0, which first calls
base refresh0x67b520. For newly created component key0x92c5e0, base refresh
queries interface identifier function0x4039f0 through0x5d59f0 and stores it
at owner+0x78 (0x67b557..0x67b564). Body constructor0x6b57b0 registers that
identifier at body+0x48, later given vtable0x8ac390 by0x6b59f0. Thus the
vehicle callback0x686ab0 (ECX=vehicle interface at owner+0x2c, loads+0x4c)
returns this rigid-body interface.0x669770 calls it and tail-jumps through
rigid-body slot+0xa8, whose native implementation0x68b9d0 is a single RET.
It does not set a semantic integer mode or boolean; EAX still contains the
interface pointer in this chain. Any engine context field described as a
mode based only on decompiled return types must be checked against upstream
assembly.0x6b6240 is a SimpleRigidBody destructor thunk reached only by
reading beyond the other interface's actual table, not the BMW slot target.

Subsequent derived-interface evidence corrects the engine interpretation:
owner+0x2c is the base ISimable interface. Actual racer IVehicle is registered
with identifier0x4040e0 at owner+0xac by0x689020 and installs vtable0x8aa828.
Its slot+0x30 is0x6880c0, which loads interface+0x98 = owner+0x144.
Constructor0x6891fe initializes that field to zero. The bare-RET base chain
above is useful negative evidence, but is not the actual derived IVehicle
mode getter used by the engine reconstruction.

## Control torque side effect

Rigid-body interface0x8ac390 slot+0x94 is0x697680. Bounded assembly retained
in `rigidbody-impulse-assembly.txt` (the filename reflects the initial question,
not the resolved operation) shows the usual state+0x5d!=2 wake gate, then
componentwise addition of the supplied vector to state+0x60/+0x64/+0x68.
It does not change linear velocity, apply inverse mass or multiply by dt.
Therefore the 0x6a9760 control side effect through this slot is an **additional
torque accumulator contribution**, not a linear body impulse.
`NativeForceAccumulator::add_torque` ports the post-gate arithmetic and its
test checks that force bits are preserved. The wake/flag caller contract remains
separate as for other accumulation helpers. This brings rigid-body tests to14.

### Complete stationary post-wheel routine 0x69d120

`NativeStopContext` and `NativeRigidBody::apply_native_stop` now port both finite-input branches; no wheel unlock is added. Evidence: existing `ghidra-components/0x69d120.txt`, `ghidra-stop-wheel` callback exports and new `native-stop-dependencies-assembly.txt` (same hash-bound executable). The threshold at VA 0x8910f0 is **0.25 (bits 0x3e800000)**, correcting an earlier unverified 0.1 reading.

Branch 1 requires ctx+bc<0.5, contactcount==wheelcount, (ctx+7c+ctx+5c)>0, ctx+4c==0, norm(ctx+60 vector)<0.25 and false body flags&0x0c. Body interface+14 scales velocity/angular velocity/force/torque by retained bc (or zero below native epsilon). IWheelmanager+54 only sets each wheel angular speed zero. Return1.

Branch2 requires ctx+bc<1, same norm<0.25, and ctx+4c<=0 (positive skips). It scales context LOCAL velocity X and angular velocity Y by bc. Body force and torque getters 671060/671070 return pooled+50/+60; 6975c0(false) rotates them with the transpose of current body orientation. Native stack tracking proves force X and torque Y multiply by -(1-bc); other components remain unchanged in correction vectors. All four vectors transform using context matrix, then full force/torque corrections ADD through+84. Consequently other accumulator axes double when context/body matrices agree. This unusual observed operation is preserved, not replaced with conventional axis damping. Interface+60/+64 (696fd0/696ff0) simply copy world linear/angular velocity with no wake call. Return2; otherwise0. The routine is timestep-independent.

Tests: `cargo test -p nfsmw-vehicle native_rigidbody --offline`: 16 passed. New regression asserts branch return values, zero-wheel-speed callback, positive-input exclusion, disabled flag, lateral/yaw damping and retained non-lateral corrections. Bit-exact x87 and original-game measured stop/restart comparison remain outstanding.
