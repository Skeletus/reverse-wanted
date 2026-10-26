# M5 forward whine: installed asset and graph evidence

The new positive candidate is **CAR_TRANNY**, a separate original DualGinsu
component. Its selection is supported by native ownership and installed BMW
parameters. It was previously omitted from playback. This audit does not
establish that every narrowband feature in the supplied mixed recording comes
from this component, and does not change the user-approved engine sound.

All installed files were read only. The independently reproducible asset audit is
`tools/vehicle-audio-whine-assets.py`; its complete output is
`vehicle-audio-whine-assets.json`. Source executable SHA256 remains
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c` and
attributes SHA256 remains
`3d0362f2c052b2f93576852f504cb7806b14eefbf83b8531d45dc1d430ec6337`.

## Positive original transmission sound binding

- Current BMW pvehicle: class4a97ec8f/node4e085fb3, modelBMWM3GTRE46.
- Selected engineaudio: class50eab0e6/node799fb9ea, original `tvr_cerb`.
- Original dense layout **byte+a3 is1**. Bank index+94 is66.
- Native `4ee1c0` creates DualGinsu+30 from descriptor914814/name8f0260
  (`CAR_TRANNY`) when cache role228 is0 and profile byte+a3 is nonzero.
  This is separate from the eight-player CAR_ENGINE instance and reverse-only
  CAR_WHINE. The local player role is closed in the companion native ledger.
- Exact installed resource: `SOUND/ENGINE/CAR_TRANNY.abk`,40,804bytes,
  SHA256 `fce5bd8ed3ef4ab7d14c52610cd59901f00d6000d87050ef6c10631eca4f8d6c`.
- The native packet is nine words from `4ee3e0`; bank index is capped to60.
  Packet1 is **length(vehicle linear velocity)*15**, not engine RPM.
  Existing `4b15e0` assembly at4b1868..1874 calls402240 on its cached velocity
  vector and stores cache+a4. New bounded export
  `vehicle-audio-whine-speed-source/0x402240.txt` proves the three-component
  Euclidean norm. See `vehicle-audio-whine-native.md` for complete packet sources.

**Provider/unit boundary:** the actual Rust input is its existing three-component
linear velocity in m/s. Original`4b15e0 ->402240 ->cache+a4` has no extra scalar,
and native`4ee3e0` applies exactly15. Original SoundRacer`6b45c0` calls
Simable.v70 at6b475c and places its result in the creation argument packet+8
at6b4773, before`6f4400` dispatch. This bounded pass has not closed that packet's
final binding to the cache writer's vector pointer+20 or the original v70
getter's unit provenance. Thus using current Rust linear velocity is an explicit
integration boundary; the audit does not claim bit-exact original input units.
Raw candidate exports prefixed`vehicle-audio-whine-physics-*` and
`vehicle-audio-whine-source-register*` do not close this missing binding.
In particular the named SFXCTL_Physics factory4bd010 is not proven to construct
the separate cache writer record used by4b15e0. No scale was invented to fit the
recording, and this remaining gap is not concealed by engine or physics tuning.

## Sound samples and exact graph

`vehicle-audio-whine-tranny-bank.json` records the full ABKC/BNKl metadata:

| BNKl index | Format | Samples | Original half-open loop |
| --- | --- | ---: | --- |
| 1 | mono36kHz, EA-XA codec10/version2 | 32367 | [0,32367) |
| 2 | mono36kHz, EA-XA codec10/version2 | 36498 | [0,36498) |

The module is at file5c, code[a4,360), graph data[360,798), three player nodes
154/34c/3c4, and shared two-sample table798. Five packed original curves govern
the controller. Every original instruction and admitted operand shape is checked
by `tools/vehicle-audio-whine-tranny-graph.py` against original bytes before
generating119 safe graph operations and39 imported primitive calls.

The original loader81ab36 resolves E8 operands as primitive **indices**, using
table90bc40. No bank code is executed or patched in the installation. The
independent bounded Ghidra check uses labelled scratch-only import stubs and
retains its full manifest/source hash in
`vehicle-audio-whine-tranny-ghidra/`. Raw unpatched assembly is
`vehicle-audio-whine-tranny-controller.asm.txt`.

Code/data/curve-and-sample-table FNV64 guards are enforced before real-time
execution. Module/player offsets and six-control player layouts are validated.
The isolated new files are `audio_tranny_bank.rs` and
`audio_tranny_bank_program.rs`. The API returns three commands with actual
sample index, original gain/pitch, playing state, generation and raw controls;
the parent integration owns playback/mixing and the existing50Hz graph clock.

Most primitives reuse the separately recovered engine-bank implementations.
Additional original dependencies, newly exported and ported here:

| Index | Source | Verified behavior |
| --- | --- | --- |
| 11 | 819b49 | Resettable one-shot timer; tests elapsed>=duration before adding the current interval |
| 12 | 819b90 | First asserted trigger selects its paired value; no trigger retains the prior value |
| 14 | 819c07 +819be2 | Multi-segment envelope; state1 starts/advances,2 holds,3 can enter release; segment-end and final-zero ordering preserved |

Evidence is in `vehicle-audio-whine-tranny-primitives/` and
`vehicle-audio-whine-tranny-envelope/`. Original constants, timers, sampled
curves, waveform tables and gain lifecycle remain source-derived. No generic
gear whine oscillator, invented RPM formula or sampled replacement was added.

`vehicle-audio-whine-tranny-tests.log`: **6/6 pass**, including native primitive
goldens, actual bank mutation guards, command golden values, finite speed/shift
domain and reset replay. `vehicle-audio-whine-tranny-probe.csv` preserves the
packet probe. These tests execute reconstructed graph logic, not the shipped
original instructions; they are not matched game telemetry.

For packet `[60,500,32767,0,4096,25000,0,0,0]` after150 original20ms steps,
player0 is stopped; player1 uses sample2, gain1016/32767, pitch4648/4096;
player2 uses sample1, gain16884/32767, pitch5148/4096. At speedcontrol1000 the
respective gain/pitch integers are7866/5849 and17707/6349. These are graph
regression outputs, not tuned target levels. Startup gain follows original
byte quantization until its requested target changes.

## Rejected forced-induction substitution

The real audio class is **turbosfx55624a85**, not guessed turboaudio c264dd58.
BMW pvehicle sparse0e9bfb66 has a sole16-byte row:
`[55624a85,eec2271a(default),0,threshold0]`, capacity1,count1. Native4f3580
disables its component for the default node, and4ecf40 exits before events.
The default's resource text `TURBO_TUN_SML_0_MB.abk` therefore does not establish
audible BMW turbo playback. Current7f440672 stage sparse field is absent
through BMW/default inheritance, base pvehicle dense+44 is0; with only one
selector row, stage cannot choose a different static BMW audio node.

The same default selector is verified for career-start39dae0f8,
bmwm3gtrcd88083f and4c23eb8b as well as playable4e085fb3. All113 pvehicle
selectors and all18 turbosfx profiles are recorded. SC_GENERIC572af7ce,
SC_MBZ6329736a, SC_MUSTANG051b079e and SC_COBRA87847a68 are real profiles
selected by other vehicles/tuning stages. None is selected by these BMW rows.
All32 installed TURBO banks have metadata inventories; presence and similar
listening impressions do not authorize substituting them.

Original global9142a4 can provide a prior owner's profile in4e4fd0. Actual
recording-time global contents were not observed, so static mapping is not an
absolute statement about every possible original multi-vehicle runtime.

Physical induction is a separate classc92a0142. BMW selects default plus
node4e085fb3; its28-byte layout contains seven physical floats and no audio
reference. Engineaudio+30 refers to classff77f451/node996d51cf, a16-byte scalar
profile (300,1000,6000,.5; inherited sparse49fb8ce5=700), not a hidden sound bank.

## Selected-source spectrum, observations only

`tools/vehicle-audio-whine-source.rs` exports only the configured eight CAR66
samples and two TVR GIN sweeps through the current verified decoder.
`tools/vehicle-audio-whine-spectrum.py` uses the independently verified SSE
float-history EA-XA model for the newly bound two CAR_TRANNY samples.
Original metadata and decoded f32 hashes are retained in
`vehicle-audio-whine-source-spectrum.json`; raw sources are in
`vehicle-audio-whine-sources/`. No unrelated assets were exported.

The measurement uses a full-source Hann FFT and2048-sample/50% overlap windows.
CAR_TRANNY sample1 has a strong677.4Hz component (10.17% of total20Hz+ energy
within five FFT bins), plus451.6/1356.9/1062.2/957.6Hz components. Sample2 has
1051.5Hz (7.57%) and2092.1Hz (5.13%), plus1024.8/1147.1Hz components.
CAR66's largest energy usually lies at96–112Hz fundamentals, with distinct
higher harmonics. TVR GIN sweeps are nonstationary and require native grain
selection/transposition; a full-sweep FFT is not the runtime engine spectrum.

These source components make CAR_TRANNY a plausible positive forward tonal
layer. Exact runtime pitch, gain, spatialization and synchronized driving
measurements are required before attributing the recording's approximately
900Hz or2700Hz ridges to it. No complete whine or overall audio parity is claimed.
