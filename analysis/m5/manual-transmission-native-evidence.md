# Manual transmission native evidence

Investigated 2026-10-17 against `D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe`, SHA256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. These are static executable observations, not observations of original execution. The user's recording establishes manual mode throughout, Q down / E up, but does not record key timestamps or clutch telemetry.

This pass reuses the existing physics ledger and recovers only bounded explicit seeds with installed standalone Ghidra and original assembly. No new REA connector request was made because earlier attempts repeatedly timed out. No original file, suspension code or rendering code was modified by this investigation.

## Fully manual versus automatic override

The distinction is decisive: **fully manual requests do not pass through `6af600`**. That routine implements a temporary manual override of automatic control and imposes extra restrictions. Applying its 1.25-second override or positive shift-timer rejection to fully manual Q/E input would contradict the original call chain.

1. `InputPlayer 6a8870` accumulates input events and calls `69ce20(delta)` before pedal-direction `69cef0` and idle-brake `69cd70`. The original byte event / physical-key binding is documented separately; this investigation starts from the signed delta.
2. `69ce20` queries interface identifier `404010` through the vehicle. Constructor `6b37b0` registers that interface at **EngineRacer+4c**, installing table **8ab720**. Slots +4 / +8 / +c map to `6a0590` current ordinal / `6a0660` maximum ordinal / **6af440 request**.
3. `69ce20` queries InputPlayer's embedded IInput interface **object+48**, slot **+40**. Table **8ac670**, installed by `6b6790`, resolves that slot to **68d090**.
4. If that mode getter returns false, `69ce20` directly calls interface `404010` slot+c. **6af440 subtracts4c from ECX and calls6a0aa0(target,0)**.
5. If the mode getter returns true, `69ce20` calls `695810`, which queries identifier **68a8a0** using the same engine's owner. Constructor `6b37b0` registers this at **EngineRacer+68**, table **8ab6c0**. Slot+4 is **6af600**.
6. Both paths ultimately reach `6a0aa0`. Its primary vtable slot+30 is **6920d0**, proven by table **8ab758** and the constructor's primary-table write.

The table bytes and SHA are retained in `manual-transmission-vtables.json`. Independent original assembly is retained in `manual-engine-constructor-assembly.txt`, `manual-engine-interface-assembly.txt`, `manual-interface-getters-assembly.txt`, `manual-player-constructor-assembly.txt` and `manual-input-mode-getters-assembly.txt`. The first getter assembly range starts inside an unrelated prior routine; only exact established entries6a04d0 onward are authoritative. Fresh pseudocode and instruction exports are in `ghidra-manual-native/` and `ghidra-manual-mode/`, with bounded-run logs beside them.

## Exact manual acceptance and neutral

`69ce20` rejects a zero delta, absent vehicle/interface, current reverse ordinal0, and an unchanged target. It computes `clamp(current+delta, 1, max_ordinal)`. Thus **Q from first ordinal2 may request neutral ordinal1; Q/E do not directly select reverse**. IVehicle slot+20 can additionally prohibit target ordinals greater than2; its ordinary racer getter `688110` returns interface byte+b1 nonzero. The semantic state and its writers remain unresolved and must not be renamed as engine damage without further evidence. The ordinary healthy playable adapter has this gate false.

There is no RPM, throttle, tire-contact or shift-timer rejection in the fully manual request path. `6a0aa0` validates target against the maximum and nonnegativity, dispatches its virtual setter, writes event/result+184, and clears candidate+188 on success. `6920d0` validates target against the live ratio count, nonnegativity and changed gear; it then:

- Sets **Engine+88 =691bd0(target)**; downshifts multiply the result by original global8910f0=.25.
- Writes **Engine+84 = target ordinal immediately**.
- Changes clutch **Engine+198 from0 to2**; existing clutch states1/2 are preserved.
- Returns success without changing engine angular speed, coupled angular speed or wheel angular speeds.

Neither function checks whether Engine+88 is already positive. A second fully manual request during an existing transition can replace the selected gear and timer. Introducing a generic debounce timer or shift queue in physics would add unsupported policy. Host keyboard edge handling still must avoid treating OS auto-repeat as deliberate new presses; that adapter is separate from the native acceptance rule.

The neutral request precedes `69cef0`, so raw pedal/direction input can legitimately replace it in the same input update. A regression for manual neutral must distinguish zero-pedal input from a neutral request made while holding throttle. The recovered `6af740` already has a neutral engine-only rotational path; reaching it is part of the integration dependency, not grounds to invent a neutral RPM formula.

## Automatic override wrapper restrictions

For `6af600`, ECX is **Engine+68**. Its ECX−1c is **Engine+4c**, an engine interface, not an external vehicle owner. Therefore:

- Interface slot+10 = **6a05a0**, reading Engine+88>0: reject an active shift timer.
- Interface slot+2c = **6a05d0**, reading **Engine+188 candidate**.
- Reject target<2 or unchanged target.
- Reject an upshift when candidate==1; reject a downshift when candidate==2.
- On successful shared setter, write **Engine+10c =1.25 seconds**.

The manual mode path bypasses all of these override-only tests. Existing `6af670` override decay remains legitimate for automatic override, not an artificial fully manual shift delay.

## Original mode source and initialization boundary

`68d090` is evaluated as an IInput getter, rather than a separate mode bit stored in EngineRacer. Its exact priority is:

1. If interface pointer **IInput+38** exists and its slot+c returns true, return true (automatic dispatch allowed).
2. Query owner **IInput−14**, slot+20, then its player settings getter+14. If the resulting record's byte **+11 equals1**, return false (the manual branch).
3. Otherwise return **IVehicle pointer IInput+34, slot+30 !=1**.

InputPlayer constructor `6b6790` installs IInput table8ac670; its vehicle+7c is looked up with4040e0 and override+80 with403770. `manual-player-input-base-constructor-assembly.txt` retains base input initialization. The complete menu/profile persistence, settings-record concrete type and override-interface implementation are not reconstructed. Exposing a host manual/automatic selection represents this recovered branch and the user's persistent manual preference; it does not establish original profile/menu parity.

`6af670` queries the same Engine+110 IInput slot+40 before invoking automatic `6af490`; **only automatic dispatch is suppressed in manual mode**. Shift-timer decrement and override decay still run. Original `6af740` computes the coupled-RPM candidate at its tail when clutch state0 and IVehicle slot+20 is false, independently of the manual mode flag. Keep that candidate calculation active for suggestions/diagnostics and shared dependencies, even when automatic selection is disabled.

## Transition and recording implications

The ratio-dependent timer from BMW transmission+7c=.25 gives second-gear2.53×.25=.6325seconds, third1.67×.25=.4175seconds. Those are shift-state/lockout values, not measured keyboard latency or a mandatory zero-torque duration. `6920d0` can publish the new gear immediately while crank RPM remains high, matching the recording's qualitative order at **(32.3,32.4] 1→2** and **(33.9,34.0] 2→3**.

The active original clutch path `691a10` steps before `6af740`'s engagement request. The existing native request `6919c0` transitions fully open state2 to timed state1; in higher gears the recovered engagement request is .25seconds, low-gear request .05seconds. Torque and RPM response must continue through native crank/wheel feedback. Do not force an RPM ratio drop, interpolate the HUD needle as a substitute, or add a synthetic torque-cut timer. The video is sampled every.1seconds around these shifts, does not show E-key actuation times, and cannot establish clutch timing numerically.

## Safe integration requirements and remaining gaps

- Preserve the existing original automatic path as selectable behavior. Manual disables only original automatic dispatch, retaining native timers, candidate, clutch, induction, torque accumulation and wheel integration.
- Pass accepted Q/E requests before pedal helpers, using original ordinals and direct shared setter. Permit native rapid consecutive requests; do not borrow auto-override restrictions.
- Keep suspension, tire and rigid-body kernels unchanged. Use recording comparisons to validate observable gear-before-RPM ordering, not to fit arbitrary delays or grip coefficients.
- Test neutral fromfirst, boundaries, currentreverse rejection, samegear no-op, shift-duringtransition, clutchstatepreservation, manual firstgear retention at high coupledRPM, and automatic regression behavior.
- Remaining gaps: full original input physical-key/repeat mapping, settings persistence/override lifecycle, IVehicle state-byte semantics/writers, event/audio allocation effects, original engine/tire telemetry and exact cadence. Bounded Ghidra pseudocode has unresolved conventions/types; assembly and constructor/table mappings take precedence.

No claim of matched original gear-change latency, clutch torque, engine RPM trajectory or handling parity follows from this static chain alone.

## Follow-up: original tachometer feed during a shift

The recording's needle is not direct telemetry of physical crank RPM. A bounded follow-up closes an upstream adapter gap without changing transmission physics. New exports in `ghidra-manual-hud-feed/` recover **6f13f0**, **6eba30**, **40e4a0**, **6a03a0**, and **6927a0**. `manual-hud-rpm-*.txt` retain independent source assembly; `manual-hud-rpm-constants.json` retains exact original f32 globals.

The existing HUD setter59eb30 is a direct copy and update57a6e0 has no temporal needle filter. However, caller **6f13f0**, at6f1533 and6f1579, reads the engine interface **404020**, slot+4, then supplies that result to HUD interface565190 slot+4=59eb30. Engine constructor6b37b0 registers404020 at **Engine+54**, table **8ab6e0**; slot+4=**6a03a0**, which reads interface+12c, hence **Engine+180**. This is a separate, filtered RPM state, not crank angular speed Engine+ec.

Caller6f13f0 can choose an alternate interface694080 slot+4 when IVehicle+20 is false and IVehicle+30!=1, if that interface exists. The branch is retained and its alternative implementation is unresolved. Do not assert that a player manual profile alone proves IVehicle+30==1. The ordinary EngineRacer feed is nevertheless explicitly recovered, and the previous raw-crank HUD adapter was incomplete.

### Filter6927a0 and its exact inputs

The cdecl six-argument order established by original6b004a..6b008d assembly is:

`6927a0(shift_or_open, gear_ordinal, dt, prior_display_rpm, current_crank_rpm, contact_fraction)`.

- `shift_or_open` is primary virtual+2c **6a04e0** (shift_remaining>0), OR clutch state==2, evaluated near the end of6af740 after native clutch/crank processing.
- `current_crank_rpm` is **post-integration Engine+ec ×9.549296379089355f**, spilled to f32 on the argument stack.
- `prior_display_rpm` is **Engine+180**; the return overwrites that field at6b008d, once per native6af740 call before candidate generation.
- `contact_fraction` is the earlier6af84e wheel-interface slot+4c integer multiplied by **8910f0=.25f**, floored to.25f. The wheel-interface table8abac8 slot+4c is **6a96c0**, reading interface+b0. This divisor is **not engine rotational inertia**. In the active adapter the corresponding grounded-wheel count supplies max(contact_count×.25,.25).
- The first raw constructor state is zero at6b3a5a, and reset **6a0760** writes **Engine+180 = engine layout+5c idleRPM** at6a0786. The ready-to-drive BMW starts displayRPM800, preserving physical crank initialization separately.

Exact arithmetic, valid finite inputs:

```text
fast = (shift_or_open && gear_ordinal > 2) || gear_ordinal == 1
k = fast ? 15.0f : 2.5f
fall_rate = f32((-k / contact_fraction) * 1000.0f)
chosen = current_crank_rpm
if dt > 0 and (current_crank_rpm - prior_display_rpm) / dt < fall_rate:
    candidate = f32(fall_rate * dt + prior_display_rpm)
    if current_crank_rpm <= candidate:
        chosen = candidate
return f32(chosen * 0.550000011920929f + prior_display_rpm * 0.44999998807907104f)
```

The original uses x87 intermediates, spilling fall_rate and candidate to f32 at6927da/692812, and the final result to f32 at6b008d. The last blend uses fixed original per-update weights, not exp(-rate×dt). Preserve those weights instead of fitting a new needle animation to the video. Original update cadence and exact x87 parity remain unmeasured. The conditional limits downward slew; upward motion still receives the blend. The fast condition deliberately allows faster downward motion in a shift/open clutch or neutral.

### Correct original dial-range input

At6f1584 the caller queries404020 slot+c=**6a03b0**, returning engine layout+54, the **torque-domain upper RPM9500**. It pushes that as the second HUD argument. At6f1591 it queries slot+8=**6a03d0**, returning layout+58, the **limiter8500**, and pushes that as the first argument. HUD slot+8=**59eb40** writes first argument to fullHUD+58 and second to fullHUD+5c.

Thus the native ordinary BMW chain supplies **redline/limiter8500 and range9500**. Existing569730 selects **10000** from9500. Supplying limiter8500 as both values incorrectly selected9000 in the previous adapter. The recording's10000 artwork is consistent with this recovered caller; correcting the adapter does not require changing physical limiter or torque-domain parameters.

For shift validation, record physical crankRPM and native displayRPM separately. Compare sampled video needle angles against displayRPM using the recovered10000 dial, while retaining the video's unknown key timestamps, original cadence, alternate-feed branch and pixel-reading uncertainty. The filtered feed does not by itself establish matched clutch/RPM dynamics.

### Bounded alternate694080 registration check

The alternate is a real independent component state. Scanning the hash-matched executable for the exact interface identifier finds its sole registration at **6b4605** in a separate constructor **6b45c0**, registering component+4c and ultimately installing table **8ab9c4**. Slot+4 is **6a3f20**, which directly returns interface+30, hence **component+7c**. EngineRacer constructor6b37b0 does not itself register694080.

Derived constructors **6b47c0**, **6b49a0**, **6b4b10** call6b45c0 and install respective interface tables **8ac05c /8ac0a4 /8ac0ec**. Their slot+4 also remains6a3f20. This establishes an alternate cached RPM value, rather than an alias to Engine+180. It does **not** establish which derived component is attached to the recorded BMW, whether the alternate is present at runtime, or how its+7c state is produced. Those questions remain open; the ordinary engine feed must not be described as proven to match the recorded HUD feed.

`manual-hud-alternate-{registration,getter,derived}-assembly.txt` and SHA-bound `manual-hud-alternate-vtables.json` preserve this narrow follow-up. No alternate filter, guessed component-presence flag or physics change was introduced.
