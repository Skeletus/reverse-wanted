# Original dynamic-body collision coupling

Read-only investigation, 2026-10-31. This pass reuses retained Ghidra 12.1.4
explicit-seed exports bound to executable SHA-256
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
`inspect_evidence.py` freshly checks that executable identity, the attribute
carrier hash, actual vtable pointer bytes and relevant attribute values. Output:
`native-coupling-evidence.json`. These are static observations, not gameplay
measurements or proof of complete solver parity.

REA opened the supplied executable with Ghidra 12.1.4 and confirmed that SHA-256.
A focused `analyze_function(0x487310)` follow-up timed out after 300 seconds before
returning function evidence. No result is attributed to that failed query; the
session was closed. The matching retained explicit-seed Ghidra exports below
already establish the supported configurations' positive-only mass-factor branch
is skipped, and provide the complete collision-inertia consumer chain.

## Confirmed root distinction: derived vehicle callback

**The supported cone/pylon pair uses a specialized, attribute-gated one-way
response.** An initial inspection of the base RigidBody vtable alone was
incomplete: the BMW uses **RBVehicle**, whose `+0x38` override is `0x69abf0`.
The complete derived callback is freshly disassembled in
[0069abf0.asm.txt](0069abf0.asm.txt). It invokes the base inertia hook first, then
marks the vehicle's contact packet fixed for eligible movable smackables.
The collision-only inertia factors below remain real, but do not explain the
supported cone pair as a two-way collision.

### BMW callback reachability

`pvehicle/bmwm3gtre46` (`4e085fb3`, V+19690) inherits racers (`a6abc921`, V+18cd8),
cars (`e3df4bfd`, V+189b0), then default (`eec2271a`, V+188a8). Default field
**8ba55001** at V+18998 references A+2d570, whose +8 is **3109b00f**, the native
case-sensitive hash of **RBVehicle**. This descriptor is
`BEHAVIOR_MECHANIC_RIGIDBODY`; `887990` initializes it with `4519d0`. Unlike the
lowercasing inventory convenience helper, this original descriptor hash preserves
case. `67f0d0` resolves that field through owner+d0 and reads target+8 at67f466;
`685240` selects the body component and `684bb0` adds it. Its remote-owner branch
selects RBRemote; that is not the ordinary local BMW path.

Registration `887fe0` hashes RBVehicle at8add54 and registers factory6b9490.
That factory calls constructor6b7ad0 at6b955c. Constructor6b7ad0 calls base6b59f0
then installs primary vtable **8ac938** at6b7b4b; fresh pointer bytes resolve
`+38` to **69abf0** (and separate wall `+34` to68bd60). See the bounded factory,
constructor and registration disassemblies beside this file and machine-readable
`bmw_body_selection` / `primary_callback_slots`.

### Exact per-pair guard and effect

1. `69ac08` calls base6982a0. `69ac15` asks the other body's interface+48 slot+10
   for kind. Smackable is **kind2**: owner688660 passes immediate2 to6883e0;
   6883e0 stores second argument atowner+5c; owner interface+2c slot+4 (686a30)
   returns it. Base body6b59f0 copies that tobody+108 at6b5c04. Body interface+48
   slot+10 (670e10) returns body+108.
2. At69ade1, only kind2 enters the smackable branch. Other interface+60 slot+34
   (698270) must return false. It tests specs+fd and pooled state+1c bit2;
   these represent permanent/dynamic pinning. Fresh smackable specs+fd is0.
3. `69adfb` obtains the other owner; owner slot+44 (686a40) returns its attribute
   wrapper atowner+64. `696180` queries **1f989f01** at696198 and returns its
   Boolean value. Only a successful lookup with true output enters69ae1f.
4. **69ae1f writes the VEHICLE packet+c8=1, packet+cc=0.** It does not freeze the
   prop or change the persistent vehicle body. Packet+cc is the release threshold;
   zero prevents the solver's strictly-positive release-threshold branch.
5. `69ae30`'s optional positive mass override requires the packet not fixed, so
   cannot undo this. The final COM offset at69aec0 also cannot clear the pin.

The smackable schema maps **1f989f01 to layout+1c, one byte**. Both concrete cone
and pylon layouts have value1, release threshold layout+18=0, and mass+14=100:
cone file1bf90, pylon file1b2e0. Their parents are lightplasticobject and
mediumplasticobject respectively. **Current placement binding differs from the
visual model names:** all 284 supported original registrations, including the
XO_RWPilon visual model, resolve `attribute_key=390ca828` (cone). Therefore the
runtime admission policy must validate the concrete cone layout for both current
models. The separate `smackable/pylon` collection's true flag corroborates the
shared mechanism but is not the attribute binding for those placements. These are materialized concrete layouts, not
an assumption based on category names. A dynamically pinned prop is excluded by
the guard; do not apply one-way behavior to arbitrary or unknown heavy objects.
The retained [owner evidence](../../native-owner/FINDINGS.md) closes initial
pinning: `684df0` only calls body interface+50 slot+60 (`697020`) for nonzero
layout+18 (and enabled owner+100); `697020` sets state+1c bit2 and body+10c.
Both supported zero-threshold layouts bypass that setter. This is separate from
sleep/activation; do not reinterpret sleeping as pinned.
No original readable name for field1f989f01 is claimed.

### Solver meaning and host adaptation

The retained Ghidra `488f70` reads both packets' initial linear velocity at+98 and
angular velocity at+a4 even when one is fixed. Each iteration forms the relative
**contact velocity including both omega-cross-lever terms**. With vehicle fixed,
the momentum scale uses the prop mass instead of the reduced two-body mass.
The fixed-side branch skips both linear and angular velocity changes; the other
side still gets normal/tangent response. `698650` also skips fixed-side velocity
writeback at698bda..698c1c /698c52..698c98. Therefore an analytic host equivalent
must retain BMW point velocity but exclude BMW inverse mass and inverse inertia
from the responding degrees of freedom and apply the impulse only to the prop.
That analytical solver remains provisional, not a reproduction of all 32 passes.

### Remaining branches in the full wrapper

Own vehicle interface+138 slot+bc can also force the vehicle packet fixed before
kind dispatch. The kind1 branch has gameplay-dependent contact-center,
restitution, mass and inertia adjustments, with optional interface checks and
68bef0 response parameters. Their high-level gameplay semantics are not named
here; kind2 bypasses them. All other kinds retain the base hook plus optional
body+16c mass override and body+160/164/168 COM shift. Those four fields initialize
to zero in6b7ad0. No generic yaw clamp, cone mass reduction, or tire change occurs
in the recovered flagged-smackable branch.

## Additional confirmed collision-inertia distinction

The original applies **collision-only angular inertia multipliers**. BMW driving
inertia and collision response inertia are different quantities. The existing
M6.3 host prop adapter used the unscaled driving inverse inertia for both its
effective-mass calculation and angular impulse application.

| Body/configuration | Base driving inertia | Body-pair impact multipliers | Wall impact multipliers |
|---|---|---|---|
| BMW / inherited `rigidbodyspecs/racers` | approximately `[2427.66235,5283.63428,548.37689]` | **`[4,15,3]`** | `[3,1.5,3]` |
| Cone/pylon / `rigidbodyspecs/smackable` | existing recovered dimensions/mass/inertia | `[1,1,1]` | `[1,1,1]` |

The factor 15 is the **local Y inertia multiplier**, not a global yaw-speed clamp,
a linear-impulse divisor or permission to alter BMW tire forces. For an upright
BMW and the same contact impulse, its local-Y angular increment is one fifteenth
of an unscaled computation. In a complete solve the impulse can also change
because scaled inverse inertia participates in the contact response calculation.

## Exact consumer chain

1. [Body-pair response `0x698650`](../../../m6.2/native/contact/0x698650.txt)
   builds two collision packets and invokes each body's primary virtual `+0x38`
   at **`0x69897e` and `0x69899f`**. At `0x698a82` it pushes 32 passes and at
   **`0x698aa9`** invokes `0x488f70`.
2. Fresh pointer reads show primary vtables `0x8ac448` (RigidBody) and
   `0x8a98d0` (RBSmackable) both resolve `+0x38` to **`0x6982a0`**.
   [That hook](../../native-owner/exports/0x6982a0.txt) reads the body's retained
   rigidbodyspecs layout pointer at body `+0x84`, then copies layout
   **`+0x30/+0x34/+0x38`** into packet **`+0xbc/+0xc0/+0xc4`** at
   `0x6982f8..0x698316`.
3. [Solver `0x488f70`](../../native-owner/exports/0x488f70.txt) multiplies packet
   base inertia **`+0x80/+0x84/+0x88`** by those factors at
   **`0x48901d..0x48905a`** for the first body and
   **`0x48908f..0x4890cc`** for the second.
4. [Helper `0x486bd0`](../../../m6.2/frontal-impact-stability/native-leaves/0x486bd0.txt)
   reciprocates the positive scaled diagonal and transforms it to a world-space
   inverse-inertia matrix. Thus the factors reduce angular response, rather than
   multiplying an already-inverted tensor and increasing it.
5. [Helper `0x486da0`](../../../m6.2/frontal-impact-stability/native-leaves/0x486da0.txt)
   computes `dv = J/m` and `domega = Icollision_world_inverse*(r cross J)`.
   The dynamic solver applies opposite impulse candidates to the two bodies.
   The pair caller subsequently commits both resulting linear and angular
   velocities when their contact packets are not fixed.

The BMW source binding is independently established in
[M5 rigid-body evidence](../../../m5/rigidbody-findings.md): BMW pvehicle has no
own rigidbodyspecs override, inherits `pvehicle/racers`, which references
`rigidbodyspecs/racers`. Runtime loader `native_body_profile.rs::bmw_com` already
validates this inheritance and retrieves the same layout. Cone/pylon binding to
the shared smackable specification is established by the M6.3 original
registration and attribute joins.

## Original source values and schema

`GLOBAL/attributes.bin` SHA-256:
`3d0362f2c052b2f93576852f504cb7806b14eefbf83b8531d45dc1d430ec6337`.

The schema field at layout `+0x30` has key **`d4167df9`**, size 16, type key
`34fde6bb`. No readable original field name is claimed. The fourth float is read
separately by `0x6982a0` as an optional collision-mass adjustment.

- Racers layout starts at file **`0x119e0`**. File `0x11a10` contains IEEE754
  bits **`40800000 41700000 40400000 00000000`** = `[4,15,3,0]`.
- Smackable layout starts at file **`0x105b0`**. File `0x105e0` contains
  **`3f800000 3f800000 3f800000 00000000`** = `[1,1,1,0]`.
- Both fourth floats are zero, so the hook's positive-only mass adjustment branch
  is skipped for these configurations. Do not infer a different prop mass from
  this mechanism: the previously recovered cone/pylon body mass remains 100.

## Separate wall path

Base wall callback primary+34 is68b9e0; RBVehicle overrides it with68bd60.
It is separate from the body-pair specialization above. Base wall factors come
from spec+20/24/28, BMW `[3,1.5,3]`. Do not change M6.2 wall response or the BMW's
stored driving inertia to implement the lightweight smackable policy.

## Limits

The original pair solver is an iterative momentum/friction solver (32 passes),
while the current host uses an analytic passive normal impulse and provisional
world contacts. Recovering these multipliers does not validate host CCD contact
points, duplicate-contact behavior, full original friction, sleep or activation.
There is no synchronized original gameplay capture in this evidence. Tests must
separately establish yaw reduction, mirrored consistency, preserved prop launch
and unchanged no-contact/static-wall traces.
