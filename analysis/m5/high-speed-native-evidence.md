# High-speed engine and aerodynamic audit

Target: installed `speed.exe` SHA-256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`; installed `GLOBAL/ATTRIBUTES.BIN` SHA-256 `3d0362f2c052b2f93576852f504cb7806b14eefbf83b8531d45dc1d430ec6337`. BMW selection is `bmwm3gtre46` / `4e085fb3`.

This pass reuses existing bounded Ghidra exports instead of repeating their decompilation. It is a static call/data-flow audit, not an observed original-game high-speed run. `high-speed-native-parameters.json` retains read-only source values freshly extracted from the installed files. No physics, suspension, assets, geographical bounds or executable were changed by this audit.

## Aerodynamic scalar: no ordinary-player mismatch found

Authoritative assembly: `ghidra/0x6b1dd0.txt` (original SuspensionRacer update) and `ghidra-aero-force/0x68d8e0.txt` (aerodynamic consumer). At `6b1e75`, suspension+f8 is reset to zero. A nonzero value is selected only through owner-controller interface+20 and its virtual+40 special gate. At `6b2016..6b2030`, drag argument is `1 - suspension[f8] * global891050`. The executable global is .75, therefore ordinary zero-state drag scale is exactly 1. The active Rust `drag_scale: 1` is consistent with this ordinary branch. This is not evidence for all special modes; the special interface predicate's gameplay meaning remains unresolved.

The next argument is 1 ordinarily and 1.5 for context class1 (`6b2034..6b2036`), matching the active Rust selection. Optional owner modifier+10 scales both drag/downforce by `1 + modifier*.25`; the active ordinary adapter passes zero. No original-runtime modifier packet was captured here.

`68d910..68d93f` computes the native drag scalar from coast=`1-throttle`, executable coasting factor2, chassis+70=.3199999928474426, context speed magnitude+bc, and drag argument. `68d954..68d99e` multiplies that scalar by the three context velocity components, so full-throttle straight-line drag magnitude is approximately `.32 * speed_mps^2`. Active native_aero.rs has this same source-backed dependency. Downforce uses chassis+68=.30000001192092896 and is a different native speed-linear branch; increasing it to tune high-speed acceleration would not be justified.

## Engine boost and full-load modifier

Existing authoritative exports: `ghidra-powertrain-virtual/0x691d40.txt`, `0x692930.txt`, `0x692840.txt`; `ghidra-powertrain/0x6af740.txt`; prior crank-induction exports and `powertrain.md`.

Engine torque getter691d40 applies base torque672fe0, conversion global8a938c=1.3558000326156616 and `1+engine[98]`, spills the result, and (unless owner mode6) multiplies engine+fc. This is not an additional arbitrary fifth-gear torque boost. Update6af7b8 calls primary virtual+44=692930 and stores its return at+fc before subsequent torque generation. 692930 is the reservoir/use/recharge path: inactive use returns1, active use returns66bc10's modifier while consuming the reservoir according to66bc40. In a non-nitrous comparison, assuming1 matches this inactive branch. Complete nitrous behavior remains outside this ordinary audit.

The active induction step already has the original BMW low/high boost=.2/.2, vacuum=-.05, threshold=.2, rise2s and fall.25s from asset layout11e44. Threshold2340RPM, spool times and boost are executable/asset-derived. Deleting this boost or scaling it down because fifth gear feels powerful would discard recovered behavior.

## Original speed-dependent throttle reduction

692840 is called before induction and automatic/manual gear dispatch (`6af7c5`). Its forward-gear guard requires ordinal>1. It consumes engine array+2c; first sample+34 establishes speed threshold, second+38 establishes ramp width, both converted from mph by global890958=.4470300078392029. If both are positive and engine interface speed exceeds the threshold, it multiplies throttle by `1-clamp((speed-threshold)/width,0,1)`.

For this selected BMW, engine layout132f0 contains header words+2c=2 and+30=4, with reserved sample slots+34=0,+38=0 (`crank-attribute-dependencies.json`). The consumer queries452940 and falls back to6269b0 when the requested entry is absent. New bounded dependencies452940 and6269b0, independently confirmed in the saved objdump assembly sidecars, establish count=`u16(header+2)`=0 and fallback pointer9205e0. The fallback is in the PE zero-initialized tail of .data, so its loader-initial value is zero. No original live process was available to prove its later runtime contents. The ordinary initialized-zero default makes the positive-threshold test fail. A nonzero runtime write to the shared default has not been excluded by a whole-program write search. This evidence does not support inserting a350km/h threshold.

## Gearing and unresolved high-speed discrepancy

Original source ratios in `crank-attribute-dependencies.json`: first4.1, second2.53, third1.67, fourth1.23, fifth1, sixth.83, final drive3.4000000953674316. The active native crank multiplies gear ratio by final drive and original low-RPM ratio modifier, and applies native gear efficiency separately. Higher gears reduce wheel torque for equal crank torque, but actual acceleration also depends on current RPM, clutch reaction, tire force, and resisting forces. A fixed reduction per numbered gear would invent a second policy.

No inspected routine proves an unconditional350km/h rigid-body clamp. The user's maximum-speed observation is a comparison target, not an executable constant recovered here. Top speed must be checked on a controlled flat run and against matched original footage, not enforced by a new clamp. This audit found no verified mismatch in ordinary aerodynamic argument selection or existing .2 induction. Main investigation should correlate longitudinal tire force, shaft torque, wheel speed, RPM/clutch reaction and aerodynamic force in fifth/sixth; a component port can still contain a numerical error even when its source parameters are correct.

Remaining unknowns include actual original-game fifth/sixth full-throttle acceleration measurements, live owner modifier packets, runtime physics update cadence/precision, and any high-speed tire/crank integration discrepancy established by the controlled Rust traces. Suspension remains preserved.

## Additional bounded dependency recovery

`ghidra-high-speed-fallback/0x452940.txt` (body452940..452944) proves the array-count load; `0x6269b0.txt` (body6269b0..6269b5) proves its fallback pointer. `ghidra-high-speed-upper/0x66bfa0.txt` proves that initializer691ed0's engine+194 value is a maximum sampled power calculation over engine and induction wrappers. It scans the source torque samples at their source RPM positions, multiplies `(1+boost)*torque*RPM*global8a9390`, and retains the greatest power. It does not inspect transmission, implement a top-speed clamp, or return a350km/h target.

Reinspection of high-speed crank assembly6af740 found active high-gear branches represented by existing native_crank.rs: fully coupled clutch feedback6afc53 onward; high-gear delta reaction clamp6afda6..6afddb; angular acceleration/integration6aff3a..6aff69; airborne wheel limiting and engine limiter follow. The low-gear assists6afddf..6afe47 and6afecb..6aff3a are ordinal<=2 and do not establish a fifth/sixth-gear reduction. The effect timerengine+1a8 can modulate engine angular speed via sine when active; active Rust ordinary context omits that effect. Its gameplay predicate is unresolved, so introducing it as a high-speed limiter is unsupported.

Transmission+78=500 remains unnamed in this bounded audit. The inspected crank accesses transmission+6c,+70,+74,+80; its object+78 references are a separate Engine interface and must not be confused with transmission layout+78. No verified consumer establishes500 as a torque cap. Changing torque to500 because the field has a convenient magnitude would invent semantics.

Fresh raw extraction confirms transmission layout1e7ac, final-drive+80=3.4000000953674316. The3.4 active loader value agrees with native6af8ba..6af8d2. An earlier working-note2.7 value was an audit transcription error and has been corrected; it is not a conflict in the recovered asset ledger.
