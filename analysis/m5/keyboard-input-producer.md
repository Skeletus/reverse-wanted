# Keyboard input producer and controller record boundary

Original executable SHA256: `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.

This is a bounded continuation of player-steering.md. The comparison device is keyboard, confirmed by the user; no handling tuning is authorized.

## Recovered input transfer

`6b6790` registers InputPlayer's IInput at object+48 with table8ac670. Slot14 is `69cb80`: a direct float store at interface+c, hence object+54 (InputPacket+4 steering). Slot8 `69cbb0` returns object+50 packet. Suspension `69d4d0` clamps packet+4 to [-1,1] and writes physics context+8c.

InputPlayer's secondary interface at object+74 has callback `6a8870`. This drains the action queue, stores event payloads for action1 and action2 in held axes, then passes their difference to IInput.slot14. The held axes are object+318/+314 and initialized to zero. There is no time-dependent steering interpolation between these action values and context+8c.

The queue producer is `6450c0` -> `6448e0` -> `642c90`. Bindings select a physical-device record, whose +c points at a raw float. Binding type0 normalizes the float against configured low/high cutoffs; types1/2 produce exact zero/one from a .5 threshold; types3/4 produce exact zero/one from a configured threshold. `6448e0` emits changed values according to binding type/edge; `6440b0` enqueues them. These routines do not contain a timestep-based ramp. Binding construction `6479d0` reads action configuration and matches physical record keys. `648140`/`648160` configure the bindings; `68cfd0` resets the queue rather than polling it. The candidate6b68f0 is a deleting destructor, not a steering update.

Evidence: ghidra-keyboard-input-shape, ghidra-keyboard-event-source, ghidra-keyboard-action-filter, and keyboard-action-values-assembly.txt. The physical OS keyboard float producer and the actual selected keyboard binding records remain unresolved. Therefore this does not prove that the complete original keyboard path has no upstream ramp, and it does not justify adding one to Rust.

## Controller-dependent rear grip

The optional addition in `6a9b40` is not a boolean virtual return. The call at6a9c68 invokes controller.slot14, then, if the returned pointer is nonnull, reads byte[pointer+0x12]. Zero adds2.5 to the rear-grip mixing amount; nonzero does not. The source's null branch also adds nothing.

Controller tables8b0b10 and8b0bd0 use getter `6e99a0`: index=interface+1c; negative index returns null; otherwise it returns `[global91cf90+10]+0x80+index*20`. The interface is object+4c, so index is object+68. Constructor6fca30 initializes that index to -1. Later player assignment and the indexed record byte are not established. Other controller table8b0c80.slot14 is `6f9310`, exactly XOR EAX,EAX;RET, thus always null. Evidence: steering-controller-packet.txt, steering-controller-6fca40.txt, controller-record-other-getter.txt, ghidra-controls-typed/0x6a9b40.txt.

The host's absent-controller flag is source-supported for its current absent-controller adapter, but is not proof of the original active keyboard player's rear-grip setting. Do not enable the2.5 addition based on keyboard identity or feel. Closing this requires the actual controller class/index and record byte during original driving, or its complete initialization provenance.

## Timing boundary

The source ring capacities33 and9 are verified from .55*60 and .15*60. Rust currently updates them at the120Hz native substep, giving effective .275s/.075s histories. Original input/control scheduler cadence remains unmeasured. `6e8de0` only returns clock global9885d8 and does not establish update frequency. No timestep, history capacity, suspension, grip or raw-input ramp was changed in this investigation.
