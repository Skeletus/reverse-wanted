# M5 suspension and contact dependency recovery

Executable SHA256: `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
Native implementation: `crates/nfsmw-vehicle/src/native_suspension.rs`.
This module now contains the scalar force law and recovered contact-to-force
caller algebra. Original spatial triangle selection is an explicit adapter
boundary; playable integration is owned by the separate vehicle adapter.

## Call path and scalar force algorithm

`ghidra-components/0x6b1dd0.txt` records the suspension update caller.
It builds context through `0069d4d0`, initializes/reset wheel force and torque
accumulators through `0068dfe0`, applies steering/drivetrain dependencies,
then calls `006aa020`. The corrected typed export
`ghidra-wheel-corrected/0x6aa020.txt` retains the authoritative assembly.

Within `006aa615..006aa745`, after native contact/travel checks:

```text
velocity = (compression - previousCompression) / dt
spring = (compression * progressive + 1) * stiffness * compression
if digressionVelocity > epsilon and exponent < 1 and abs(velocity) > digressionVelocity:
    velocity = sign(velocity) * digressionVelocity * (abs(velocity)/digressionVelocity)^exponent
damping = velocity * (compressionDamper if velocity > 0 else reboundDamper)
if damping > contextMass * dampingCutoff: damping = 0
force = max(damping + antiRoll + spring, 0)
```

The positive damping cutoff **discards**, rather than clamps, damping and has
no symmetric negative cutoff. Opposing axle anti-roll terms are
`(leftPreviousCompression-rightPreviousCompression)*coefficient` and its
negative. Stored compression is wheel offset `+78`.

The nonlinear dependency `007c45f0` consumes exponent in ST0 and positive
base in ST1. Its CRT paths are retained in `ghidra-suspension-deps/0x7c45f0.txt`
and `ghidra-suspension-pow/`. The fallback `007c464d` uses FYL2X then the
exponentiation helper `007ce3c0`, exported in `ghidra-suspension-exp/`.
Rust uses `powf`; floating-point results are not asserted bit-identical to
the original CRT/x87 or SSE paths.

Body suspension force is applied along chassis context up. The tire kernel
receives a separately modified normal load: native geometry derives a
cross-product/dot projection, scales it by four, subtracts three and floors
at `0.30000001192092896f`; this factor multiplies suspension force before
`0069da90`. The later assembly pass resolves the operands exactly:
with wheel forward `f` and collision normal `n`, projection is
`dot(cross(cross(f,n),f),n)`. The first cross is **not normalized**.
Initial lateral basis is `normalize(cross(n,f))`; longitudinal basis is
`normalize(cross(lateral,n))`. See `006aa3d9..006aa4c5` and
`006aa779..006aa87c`. This matters on slopes: replacing the triple cross
with unit basis vectors changes the load. Applying raw spring force as tire
normal load would omit this original behavior.

## BMW records and native unit conversions

`analysis/m3/native-attribute-records.json` preserves the original VPAK BMW
class records and hash-matched class/variant identities. The chassis data
offsets below match the accesses in `006aa020`. Class binding is established
by constructor `006b1bb0` at `006b1c5b..006b1c71`: the chassis wrapper is built
at suspension object `+c0` by `006a5440`, whose class hash is `afa210f0`.
Its layout pointer at wrapper `+8` is suspension `+c8`, read by `006aa020`.
Evidence: `ghidra-contact-radius/0x6b1bb0.txt` and
`ghidra-dispatch/0x6a5440.txt`. Inherited/tuned runtime values remain separate
from the asset base record.
Use the selected variant, not an interchange of the two BMW records.

| Chassis offset (front/rear) | Native role | bmwm3gtr | bmwm3gtre46 |
|---|---|---|---|
| `00/04` | digression exponent is 1 minus value | .3/.3 | .2/.2 |
| `08/0c` | progressive spring slope | 7.5/6 | 7.5/7.5 |
| `10/14` | travel, native inches to meters | 7/7 | 8/8 |
| `18/1c` | ride offset, inches to meters | 7.5/7.5 | 6/6 |
| `28/2c` | rebound damper | 50/50 | 75/77 |
| `30/34` | compression damper | 40/40 | 60/50 |
| `38/3c` | spring stiffness | 400/400 | 650/600 |
| `40/44` | digression velocity, inches/s to m/s | 17/17 | 20/20 |
| `48/4c` | anti-roll stiffness | 275/200 | 200/200 |
| `58` | damping cutoff before gravity and mass | 5 | 5 |

Native constants read directly from the executable PE sections:
`008a9388=0.02539999969303608f`,
`008aae8c=175.12680053710938f`,
`00891608=9.8100004196167f`. Spring, dampers and anti-roll multiply by
`008aae8c`; travel, ride offset and digression velocity multiply by
`008a9388`. Cutoff multiplies by gravity and update context `+ac`.

## Contact preparation and missing integration dependencies

The bounded contact prefix is retained in
`ghidra-suspension-deps/0x671530.txt`. It transforms the local wheel query anchor
`+6c..74`, adds body translation, and calculates point velocity as
`linearVelocity + angularVelocity cross (rotatedWheelOffset-COMOffset)`.
Its conservative query extent includes horizontal motion, downward motion
and wheel radius, with a caller-provided cap.

Crucially, that anchor is **not the visual wheel center**. Constructor
`ghidra-structure/0x69e290.txt` sets local `+70` to the negative first vector
component returned by owner interface `+54`, method `+4c`; all wheels share
that value. `original_wheel_anchors` requires this body vertical extent
explicitly. Front Z is chassis `+64`, rear Z subtracts chassis `+54`
wheelbase. X is plus/minus half the axle track after tires `+40/+44`
millimeter corrections. Tire radius goes separately to the wheel constructor
and broadphase query extent. Adding radius to the physical plane or supplying
visual tire-center Y would invent an unsupported offset.

`ghidra-suspension-pow/0x789cc0.txt` preserves the query wrapper. It dispatches
to `00779170` or `00786750`, handles current/retained contact, and writes the
normal and signed distance to wheel `+3c..48`. No valid contact returns
distance -1. The bounded follow-up in `ghidra-contact-radius/` decodes
`00779170`, `00786750`, `00402690` and the chassis constructor. It confirms
that selected raw triangle vertices occupy wheel contact object `+00..2f`.
The distance is `dot(triangleVertex0-queryAnchor,normal)`, so a ground plane
below the anchor has negative distance. No tire-radius inflation appears in
that algebra. `00402690` generates the triangle normal, flips it upward and
caps Y at `0.9998999834060669f` without renormalizing; even its degenerate
up-normal fallback passes through that cap. `original_triangle_normal`
preserves this behavior.

`triangle_contact_adapter` is deliberately labeled an adapter: it accepts a
selected render triangle plane rather than claiming original spatial lookup.
After selection it preserves the `00789cc0` previous-plane fallback and
distance sign. **Completion correction, 2026-10-18:** prior compression greater
than zero and the native enabled flag (`006716aa..006716c8`) control cached
triangle reuse, not fallback consent. The separate fifth argument is literal1
(`006716cc`). The earlier description misidentified this ABI mapping; see the
[M6.1 assembly audit](../m6.1/completion/native/CONTACT-LANDING-AUDIT.md).
Query cache selection,
inside-triangle checks (`00762d00`), broadphase and native surface lookup are
still outside this adapter.

`contact_geometry` ports native compression/travel algebra:

```text
alignment = clamp(dot(normal,bodyUp),0,1)
rawCompression = alignment*rideOffset + signedDistance
compression = clamp(rawCompression,0,maxTravel)
active = compression>0 and alignment>0.2
correction = max(previousBodyCorrection, rawCompression-maxTravel)
             when priorCompression==0 or rawCompression>maxTravel
```

Body correction is accumulated using **maximum across wheels**, never a sum.
The original also writes bottom-out time when travel is exceeded; the pure
kernel exposes `bottomed_out` for the caller to record it. Contact-miss
validity is additionally explicit at the adapter boundary.

`compose_wheel_force` preserves `006aa8fd..006aaac*`: bound the lateral force
to `+-abs(contextMass*.25/dt*lateralVelocity)` (`008910f0=.25f`), then add
body-up suspension force, lateral-axis tire force and longitudinal-axis tire
force. `suspension_application_point` ports `006aabd0..006aac73`: local Y
becomes `localY+compression-rideOffset` before chassis transformation.
`wheel_force_moment` uses the transformed application point minus translation
and transformed COM offset as the moment arm. `scale_yaw_moment` ports
`006aad9a..006aae07`: project the summed moment onto body up, scale only that
component by data at suspension `+a0` then `+4c`, additionally multiplying by
`008aad98=1.600000023841858f` when context `+c8==1`, and recombine.

All vectors use native X-right/Y-up/Z-forward coordinates. The rendering
coordinate conversion belongs at the adapter boundary.

Before active tire/suspension integration, resolve:

1. Native collision data/triangle selection; until then retain the declared
   render-triangle adapter and do not call it original contact parity.
2. The body vertical extent provided to constructor anchors and the full
   caller ride-height adjustment, with provenance rather than visual guesses.
3. Surface parameter lookup and selected runtime chassis/tuning values.
4. Connect recovered force accumulation to recovered rigid-body integration
   with a consistent native coordinate frame.
5. Matched original driving measurements.

Eight scalar/kinematic tests pass: static progressive force and paired anti-roll,
digression plus asymmetric compression/rebound signs, excessive positive
damping removal, contact point velocity/query extent, retained-plane distance,
compression/travel and slope load, force/moment signs and yaw scaling, and
native normal cap/query-anchor construction. Tests use explicit
synthetic fixtures, not tuned BMW values or behavioral parity measurements.

