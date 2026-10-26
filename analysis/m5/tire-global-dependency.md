# Lateral force global dependency: observed initialized value

## Controlled runtime observation

The parent investigation subsequently launched the original executable hidden
as owned process PID 21372 and captured read-only memory using
`tools/capture_m5_globals.py`. `runtime-globals.json` retains executable identity,
timestamps and four samples. In that initialized session, pointer 0x8f8aa8
points to 0x016e1818, whose signed integer at +8 is **1** in all four samples.
This establishes the multiplier for that observed session; it does not prove
all game states, variants or protection modes preserve the same value.
No driving inputs or handling measurements were performed by this capture.
The static encoded initialization path remains unresolved.

The same capture observes low-speed threshold 0x938298 as
0.4470300078392029 and preserves initialized zero-speed curve 0x9377d8.
The following bounded static findings explain why initialized memory was needed.

This bounded static follow-up concerns the integer multiplier read by 0x68e090
from `*(i32*)(*(u32*)0x8f8aa8+8)`. Do not label the executable bytes as a valid
runtime tire scale without checking initialization.

The original executable SHA-256 remains
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
PE .data RVA 0x4ea000 maps to raw 0x4ea000. VA 0x8f8a98 therefore maps to
file offset 0x4f8a98; its 16 bytes are `feffffff` repeated four times.
VA 0x8f8aa8 points to 0x8f8a98. The consumed signed integer at +8 is initially
-2. The neighboring float 12 is at 0x8f8a8c, not at 0x8f8a98.

Bounded literal scan of original bytes found 0x8f8a98 only at pointer 0x8f8aa8;
no literals for 0x8f8a9c/+0xa0/+0xa4. The pointer variable 0x8f8aa8 has literals
at 0x68e0f6, 0x68e161 (native tire consumer), and 0x6e6c0a.
This is not proof against indirect writes or encoded references.

The latter xref is in function 0x6e69f0 (body through 0x6e6e36), **not**
0x6e6460 (body ends 0x6e64c3). Its entry follows INT3 at 0x6e69ee/ef.
Assembly at 0x6e6bfe and 0x6e6c06 places addresses 0x8f9220 and 0x8f8aa8
into stack context before calls 0x6e6310 and 0x6e62a0. The surrounding routine
registers a window class, calls USER32 AdjustWindowRect (IAT 0x8903a0), creates
a window, and calls GetWindowRect/GetClientRect. It is not an obvious ordinary
vehicle tweak setter.

0x6e6310 falls back through 0x6e5ca0 when global callback 0x8fbe14 and mode
0x8fbe18 are zero. That path calls 0x6cc7b0, 0x6cdca0, 0x6cdb10, 0x5ac310,
and 0x6cdb20; the conversions contain bitwise/multiply encoded arithmetic.
0x6e62a0 similarly uses 0x6e5bb0 and encoded conversion helpers. Their static
exports do not establish the active callback mode or side effects on the
8f8a98 data. Descriptor-like bytes at 0x8f9220 are raw observations:
`69241641,0,1,12,13,14,0,fffffffe,1,0,4,2,1,1,2,3` (hex first/sentinel,
other integers decimal). Assigning its `12` as lateral force scale would be
an unsupported guess.

Evidence retained in `ghidra-tire-init-corrected/`: explicit seed Ghidra exports
for 0x6e69f0, 0x6e6310, 0x6e62a0, 0x6e5ca0, 0x6e5bb0, 0x6cdca0,
0x6cdb20, 0x6cdb10, 0x5ac310. `tire-global-window-init-objdump.txt` independently
retains bounded GNU objdump assembly. `ghidra-tire-init.log` retains a failed
first run with invalid interior seed 0x6e62f0; it supplied no usable exports.

The initialized-memory gate has now been satisfied for the recorded session.
The tire kernel can use explicitly recorded multiplier 1 with that provenance;
remaining force/contact/integration adapters and driving comparisons must still
be identified separately. Do not silently treat the on-disk -2 as the runtime
value or extrapolate the observed scale to unmeasured states.
