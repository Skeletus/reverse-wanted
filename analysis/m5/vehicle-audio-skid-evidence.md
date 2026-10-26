# M5 original SKID controller reconstruction

The playable adapter can now consume the original bank's wheel-dependent graph
without inventing slip thresholds or audio curves. The native bank code is
translated into a bounded safe graph program; its executable bytes are never
executed in the host. Physics remains an input producer and is not modified.

## Sources and method

- `speed.exe` SHA256
  `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
- `SOUND/SKIDS/SKID_BIG_MB.abk`, 163956 bytes, SHA256
  `cf1f35f31b732cbce6eaed4bef81a792aeb53e14c1f8e3dcd3011772d32d7402`.
- Original bank x86: file `0xb4..0xc30`, graph template `0xc30`, size `0xea0`.
  Seven player offsets in module descriptor are `52c,614,b58,c28,cc0,d84,e20`.
- [Original raw disassembly](vehicle-audio-assets-skid-controller.asm.txt),
  [bound source and scratch metadata](vehicle-audio-skid-bank/source.json),
  [141 import-index sites](vehicle-audio-skid-bank/import-index-sites.csv),
  [graph node/32 curve inventory](vehicle-audio-skid-graph-nodes.json).

The E8 operands are **import indices**, not valid relative call displacements.
The original loader `81ab36`, at `81ab81..81ab99`, reads each relocation operand,
looks up `table90bc40[index]`, subtracts operand address plus4, and writes the
relative displacement. This proves the mapping rather than relying on apparent
objdump call destinations.

The [raw Ghidra graph export](vehicle-audio-skid-bank/controller.txt) substitutes
explicit analyst-only stubs in memory, retains every replacement, and leaves the
installed source untouched. Those stub addresses are not original game addresses.
Their single-node-pointer C calling convention is independently supported by the
actual original primitive functions. The export is used to cross-check graph
dataflow; runtime uses native Rust graph operations.

`tools/inspect_m5_skid_graph.py` checks every original instruction's bytes against
the bank, admits only the complete finite emitter vocabulary, and translates all
loads, stores, signed min/max selections, wrapping arithmetic and141 primitive
calls into527 graph operations. It fails on unknown instruction shapes. The
generated Rust records code FNV64 `76714b5cbf69baa1` and the original graph-template
fingerprint, so a different controller/layout is rejected. FNV is a compatibility
check; the source evidence is independently SHA256-bound.

## Native call chain and ownership

| Routine | Verified role |
|---|---|
| `4dbdb0` | Allocates92-byte SKID packet; original defaults include+4c=25000,+54=32767; binds descriptor9147dc. |
| `4c4b90` | Reads four physical wheel cache records, contacts, slip channels and loads; scales and bounds original wheel channels. |
| `4ed9b0` | Marshals22 packet fields; signed slip−1023..1023 and loads0..1023; zeroes all six axle slip/load fields if both contact groups are absent. |
| `831a8a → 831714` | Instantiates a controller against the descriptor, invokes registered module constructors, then dispatches the initial parameter packet. |
| `81ab36` | Resolves bank imports, relocates bank-relative pointers, binds module constructor81a86b and original compiled code. |
| `81a86b` | Allocates/copies0xea0-byte graph template. Runtime block header is0x18 bytes; main graph receives `block+18`, not block start. |
| `83179c → 8311c6 → 830f0b → 81a81b` | Copies22 i32 parameters to `block+40`. Parameters are native packet+4..+58, excluding the external handle. |
| `8196c2` | Consumes/clears graph event flag. The separate close-list callback81a80f writes the flag; ordinary packet updates do not set it. |
| Bank `fileb4..c30` | Evaluates original graph and seven player nodes. |
| `81a52c` | State0/1/2 player transitions, sample selection, start/stop/continuation, and active parameter updates. |
| `81a330 / 81a451` | Native sample start and subsequent parameter updates. Device callbacks are replaced by host decoded loop voices. |

Native exports are under `vehicle-audio-skid-loader/`,
`vehicle-audio-skid-loader-valid/`, `vehicle-audio-skid-primitives/` and
`vehicle-audio-skid-lifecycle/`. One early discovery batch incorrectly seeded
`831730` inside831714 and `8315e3` at a return instruction. Those three files
are explicitly named `rejected-*` in `vehicle-audio-skid-loader2/`; use the
complete valid831714 export, not that split-body batch.

Additional bounded assembly retains the [clock initialization](vehicle-audio-skid-clock-init.asm.txt),
[device parameter setters](vehicle-audio-skid-device-params.asm.txt),
[pitch-to-device rate](vehicle-audio-skid-pitch-rate.asm.txt) and
[separate close/parameter callback lists](vehicle-audio-skid-listener-lists.asm.txt).
They were read from the same SHA-bound installed executable; no code was injected
or executed in the game.

## Recovered primitive table

The [source-bound table](vehicle-audio-skid-primitive-table.json) contains40
functions. This bank uses20 distinct imports:

| Index | Original function | Behavior used by SKID |
|---:|---|---|
|0|8196c2|Consume event flag|
|1|8196ce|Parameter node first scalar|
|4|8196e8|Graph destruction on close event|
|7|819a0f|Triggered bounded integer random value|
|8|819a32|Triggered shuffle selection without immediate full-cycle repetition|
|10|819b13|Inclusive activation/reset ranges with a one-update pulse|
|13|819bbe|Any nonzero input|
|15|819cc6|Cached, clamped original table lookup and interpolation|
|16|819dc6|Interval-based circular delay node|
|17|819e57|One-based selector; out-of-range returns0|
|20|819ed5|Maximum of signed integer inputs|
|21|819f0b|Float-scaled product of integer inputs, rounded after float store|
|22|819f57|Wrapping integer sum|
|25|819f92|Signed division; zero divisor returns0|
|27|81a52c|Player state machine|
|28|81a61d|Original sine/square/ramp/triangle modulation node|
|29|81a707|Target/duration-dependent slew state|
|30|81a7a6|Wrapping sum with upper cap|
|31|81a7cd|Subtraction with lower cap|
|35|819f3a|Two integer inputs times a float scale|

Primitive20's isolated Ghidra return type is `void`; its assembly returns the
maximum in EAX, and the original bank consumes EAX. The Rust port follows that
assembly. No arbitrary threshold replaces the32 original curve definitions.

Sine node uses the original257-entry quarter table at90bd38 and81f81a quadrant
logic. Randomness uses the original81eb58 six-word add/carry algorithm. Native
state is shared by all sound users; the host currently gives this controller a
local instance starting from original BSS zeros. This preserves the algorithm but
cannot reproduce random variation from an unmatched original session.

## Clock and player parameters

`81e668` initializes sound config9c2050 to−1. `81ed47` maps−1 to20.0ms
(894b64), clamps an explicit value to10..100ms (890bf8/890fc8), and stores
9c1b54. Delay, waveform and slew nodes consume this value. It is not the Rust
physics timestep. The device fill routine
[82049e](vehicle-audio-skid-scheduler/0x82049e.txt) advances a10ms chunk counter;
the output-frame budget is `(sample_rate*counter/100 - already_allocated) & ~15`.
Before filling that chunk, it runs81bb45, adds `10/interval_ms` to the source
phase90bf50 (initial float0.1), rounds its ordinal to9c1b58, then calls
[81bb18](vehicle-audio-skid-scheduler/0x81bb18.txt). That dispatcher traverses
callback list9c1b5c only when the ordinal changes;
[81f98a](vehicle-audio-skid-scheduler/0x81f98a.txt) then calls each compiled graph
with its stored `block+18` parameter. At default20ms this is a nominal50Hz graph
cadence, first evaluated before the initial PCM chunk at time0, independently
of rendering and physics. The host's50Hz logical updates have this executable
support. Original16-frame chunk alignment can produce small timing differences
at sample rates not divisible by1600; exact hardware callback scheduling and
original device-rate selection remain unmeasured.

`SkidController::step(&[i32;22])` advances one default interval;
`step_with_interval_ms` exposes the verified configuration mapping. Both allocate
nothing, perform no I/O, and mutate only audio state. Reset restores the original
graph template and host voice states.

Packet field+18 (`packet[5]`) is Q12 pitch. Native4ea620 converts packed signed
cents through original4e4060 tables and multiplies by4096; packed0 is unity4096.
The graph adds this field and subtracts4096 in its pitch paths. Supplying zero as
an assumed neutral value incorrectly suppresses pitch. Dynamic listener/cache
production is separate from this verified conversion.

Every voice retains original raw parameter IDs0..8. Active host conversion:

- ID0 pitch: native0..65535 clamp; Q12 unity4096. Native819fbd→81efb2 multiplies
  source sample rate by16×pitch/output rate to produce the device's Q16 rate.
- ID2 gain: native0..32767 clamp times source float896ab8, bits38000100
  (approximately1/32767), from81a02f.
- Player sample selection is clamped at the original start transition and reads
  the original five-entry table at file1ad0. `sample_index` matches decoded BNKl
  indices1..5; `generation` changes only on a start, allowing continuous loops.

Original IDs3/5/6/7/8 are retained but their device/spatial/filter effects are not
implemented in this controller. The original backend allocation, pause/resume
details, voice stealing, listener spatialization and device ramps remain host
dependencies; ordinary decoded voices assume successful allocation. This is not
a claim to reconstruct the complete original sound engine.

## Verification

`rustc --edition=2021 --test -D warnings crates/nfsmw-drive/src/audio_skid.rs`
compiled successfully. Two portable checks pass. The installed original-bank
regression verifies valid finite gains/pitches, silence with zero wheel input,
original sound activation with nonzero slip/load, decay to silence when the six
contact-dependent fields are zeroed, deterministic cloning and reset. No vehicle
or physics source is changed. See `vehicle-audio-skid-tests.log`.

Original recordings lack synchronized wheel/parameter telemetry. Visual manual
shifts and decoded mix clips are in [reference report](vehicle-audio-video-report.md).
The current port uses f32 storage and f64 arithmetic at selected original x87
store boundaries with nearest-even integer conversion; exact x87 extended
precision/control-word parity is unmeasured. Matched listening and original
runtime parameter captures remain required before asserting audio fidelity.
