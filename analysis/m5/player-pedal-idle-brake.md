# Original player pedals, reverse selection and idle brake

Bounded standalone Ghidra exports: `ghidra-direction-input` (69ce20,69cef0,69cd70), `ghidra-direction-getters` (6881b0,688110,401ae0), and `ghidra-direction-speed-cache` (6863b0,688370,688080). They identify original executable SHA256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. Raw global words and IVehicle table slots are retained in `direction-input-constants.json`.

## Recovered call chain

InputPlayer6a8870 (assembly6a8d48..6a8d92) writes raw action values through input setters, then calls69ce20(manual shift action),69cef0(raw throttle,raw brake),69cd70(raw throttle,raw brake), in that order. The last two functions RET8; their first two stack arguments and direct caller pushes establish pedal order despite incomplete untyped pseudocode. IInput virtual18 writes packet14 throttle; virtual1c writes packet18 brake (`keyboard-physics-context.md`).

69ce20 handles manual shift delta and is distinct from reverse pedal selection. It clamps its requested ordinal to[1,maxGear] and delegates through the original transmission interface; no raw signed throttle is generated.

69cef0 asks the transmission interface for actual ordinal. When nonreverse, if owner speedvalue<2.5, raw brake>0 and raw throttle==0, it requests ordinal0. When reverse, speedvalue>-5 and (raw brake==0 OR raw throttle>0), it requests ordinal2. Both speed thresholds are strict. It queries actual gear again AFTER requesting the change. Only when actual ordinal remains0 does it swap packet throttle/brake. Thus shift rejection must be honored; a request alone cannot justify the reverse pedal swap.

69cd70 runs only if BOTH raw pedals<=0. In forward/neutral (ordinal>=1), it returns unchanged when speedvalue>=8; otherwise brake=1-.75*normalize(speedvalue,0,8). In reverse, brake=1-.75*normalize(-speedvalue,0,10), with no equivalent upper-speed early return. 401ae0 returns a clamped normalized fraction, not a clamped speed. Exact rest receives brake1 for either direction. Inputs with even small positive raw throttle or brake bypass this synthesized idle brake. This is a missing original input-control stage, not a guessed tire/velocity clamp.

## Owner speed dependency

InputPlayer constructor6b6836..6b6848 queries interface identifier4040e0 and stores result atobject7c. Constructor68906b..689085 registers identifier4040e0 atownerac; its derived table8aa828 slot90 points6881b0, returning float atinterface70 (owner11c). Its slot20 points688110. The field is initialized zero by6891ad; constructor689396 loads neighboring owner118 from an attribute. The exact cache producer, update cadence, sign/units and possible alternate runtime interface implementation are NOT closed by these exports. The nearby688080 returninginterface6c is not sufficient to declare a velocity-vector cache. 688370→6863b0 refreshes pose-dependent data and is not a verified speed-cache writer. Native suspension context forward velocity is already available in m/s, but its equivalence to this cached IVehicle value must not be assumed as executable fact.

## Implementation boundary

`native_input.rs` ports recovered direction requests and pedal/idle-brake arithmetic with an explicit supplied `speed_value`. It separates request generation from actual-gear pedal mapping. Three unit tests cover strict thresholds, request-versus-actual gear, zero-input synthesis, forward gate and reverse asymmetry. Physical device mapping and speed-cache production are caller dependencies, not recovered by this pure kernel.

Original-game low-speed measurements are still absent. Compare releasing both pedals after braking with holding S: the original idle-brake path and reverse selection make those observably different controls.

## Active integration in this pass

`Vehicle::prepare_player_input` is shared by playable `Drive::step` and the low-speed keyboard scenarios. It requests the original transmission ordinal before deciding whether to swap pedals, then applies the original idle-brake arithmetic. The old playable .1 m/s reverse heuristic is removed for native handling. Direct `Vehicle::step` scenario callers retain their distinct physical signed-input convention, so those tests do not silently gain synthesized keyboard braking. Legacy nonnative handling retains its prior adapter.

The active method explicitly names `host_signed_forward_speed` and supplies current Rust forward speed in m/s to the pure kernel. This is a declared existing-architecture boundary, not a verified replacement for the original IVehicle cached field. Therefore recovered routine arithmetic and exact-rest brake1 are active, while original speed-dependent reverse/idle-brake equivalence remains unresolved. No chassis velocity clamp, tire tuning, or suspension change was added.

`cargo test -p nfsmw-vehicle native_input --offline` initially passed all three pure-kernel tests. Final shared-adapter integration validation and paired low-speed scenarios are recorded by the enclosing M5 pass.
