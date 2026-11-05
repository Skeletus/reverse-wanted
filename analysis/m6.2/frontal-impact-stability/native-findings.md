# Native frontal wall response investigation

Read-only static investigation of installed speed.exe SHA256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. REA target session was reused; focused exports used workspace-private Ghidra12.1.4 `-noanalysis`, explicit function seeds via `../native/run_bounded.py`. These text exports are Ghidra artifacts, not REA retained Evidence IDs. Assembly accompanies pseudocode because incomplete stack/type recovery mislabels some arguments. No original executable driving measurement was made.

## Correct response path

The initial seed `698ea0 -> 488f70` is the generic cache+70 object path; its 32-pass solver must not be described as the static CARP wall response. Prior recovered wall traversal `6a7110 -> 772da0` invokes body+64 interface. Constructor6b59f0 installs vtable8ac350 there; its callback pointer is699b50. That callback invokes primary body vtable+44:8ac448+44 contains699410. **699410 invokes488830 with16 passes.** Exports `native-wall/` and `native-wall-solver/` establish this distinction.

699b50 resolves material via6e9660, sets contact state bit4, and, when reported depth>0, adds `normal*depth` directly to state position before response. This is an observed native penetration correction, not evidence that the host should substitute position clamping for impulses. Caller passes a single contact packet. No shared manifold or retained warmstart is visible in these routines.

## Wall solver488830

Normalize contact normal.486e30 calculates `r = point - (position + rotation*localCOM)`.486bd0 builds transformed inverse inertia from packet inertia80/84/88 multiplied angular scale factorsbc/c0/c4 (initialized1 by packet constructor). For each iteration with temporary v and omega:

- `u = v + omega cross r`, `p = mass*u`, `pn = dot(p,n)`.
- Stop when `pn >= 0` (separating contact).
- Normal candidate `Jn = -pn*n`;4886f0 derives Coulomb tangent.
- Iteration0 records pre-impact telemetry only.
- Iteration i=1..15 multiplies normal and tangent candidates by `i/16`.
-486da0 derives `dv = J/m`, `domega = Iworld_inverse*(r cross J)` independently for normal/tangent.
- Temporary velocities receive these increments without restitution. Separate final accumulators multiply normal dv/domega by `(1+e)` and leave tangent increments unscaled. At exit those accumulated deltas are added to the original velocities.

This is an iterative momentum response, not a directly divided contact effective-mass formula. It is also not evidence for a balanced multi-point manifold algorithm. No speed/angular clamp appears in488830 or699410. Original point selection, primitive iteration, caller modifications, and ordering can influence actual frontal stability; this static analysis does not demonstrate the original resolves the host's precise pathological case.

4886f0 uses `pt = p - pn*n`. If `|pt| <= (-pn)*mu_static`, tangent candidate is `-pt` (sticking, return1). Otherwise tangent is `-pt*((-pn)*mu_dynamic/|pt|)` (sliding, return2). No tangent candidate for zero length.

## Verified BMW default coefficients

Existing M5 checked inheritance resolves BMW pvehicle -> racers -> rigidbodyspecs/racers layout at attributes.bin file119e0. Re-read source hash matches M5: `3d0362f2c052b2f93576852f504cb7806b14eefbf83b8531d45dc1d430ec6337`. Exact bits in `native-parameters.json`.

699410 reads wall array at spec+d0, values+d8/dc. Contact dynamic coefficient is min(d8,dc) multiplied material record+e8; static threshold is d8 times that material multiplier. BMW d8=.550000011920929, dc=.30000001192092896. Thus default wall mu_dynamic=.3*M, mu_static=.55*M. **M has not been recovered for every material; these are not blanket world friction constants.**

Restitution is length of body-local contact normal componentwise multiplied spec70/74/78. All three default BMW values are zero, so e=0 before the primary virtual+34 callback. That callback can modify the packet. Generic object response instead reads spec+c8=.55, cc=.35 and uses32passes; do not conflate its friction with walls.

## Host implementation boundary

A host shared contact manifold, conservative sweep, friction accumulation or ordering stabilization remains provisional unless separately matched. These findings support mass/inertia/contact-point impulses, explicit separating-contact rejection, Coulomb friction and zero default BMW wall restitution. They do not establish original manifold merging, penetration slop, CCD times, solver tolerance, warmstart lifetime or material parity. No source changes were made by this investigation.

## Follow-up: recovered collision-only angular inertia factors

Primary vtable8ac448+34 points to68b9e0, exported in `native-wall-hook/`. It only copies spec+20/+24/+28 to packet+bc/+c0/+c4. It does not change restitution or friction. The checked BMW default values are **[3,1.5,3]** (bits40400000/3fc00000/40400000). Therefore488830 transforms inverse inertia from **base inertia multiplied componentwise by[3,1.5,3]**. This is native impact-only angular response tuning, separate from the accepted M5 rigid-body integration inertia. It must not be implemented by globally modifying BMW inertia. Earlier uncertainty in this report about this particular virtual hook is resolved; other derived body vtables/runtime modifications are not covered.

For this vtable and checked BMW attributes, zero restitution is now established through the hook as well. Values remain static evidence rather than matched live original response.
