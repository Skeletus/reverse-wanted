# M5 MP3 comparison: native bank gain, codec routing, filter and shift assets

This audit separates a demonstrated implementation discrepancy from unmatched
recording levels. It does not establish original-game audio parity. Original
installation files were read only throughout.

## Source and method

- Original `speed.exe` SHA256:
  `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
- Original `GLOBAL/attributes.bin` SHA256:
  `3d0362f2c052b2f93576852f504cb7806b14eefbf83b8531d45dc1d430ec6337`.
- Bounded standalone Ghidra seed recovery through `tools/run_m5_ghidra.py`,
  preserving both pseudocode and assembly. No full-program analysis or original
  executable modification. Each export records source SHA and seed boundaries.
- Scalar/table reads: `vehicle-audio-mp3-mix-sdk-words.json`,
  `vehicle-audio-mp3-mix-scales.json`, `vehicle-audio-mp3-mix-filter-scale.json`.
  Raw pointer matches are candidates, not decoded cross-references.
- **Rejected seed:** `0x81a156` in `parameter-dispatch/` is an operand inside
  `81a10a`, not a function. It was encountered through a raw scalar reference.
  Its pseudocode is not evidence. The other dispatch entries are explicit
  function starts; control5 conclusions also require the surrounding assembly.

## Demonstrated active bank-player gain discrepancy (stage 2)

Original lifecycle, reused from `vehicle-audio-skid-lifecycle/` and
`vehicle-audio-skid-primitives/`, with newly recovered callbacks:

| Path | Original behavior | Source |
| --- | --- | --- |
| `81a52c -> 81a330` | New player invokes initialization table `90bbc0`, copies each requested target into its previous-target cache | `vehicle-audio-skid-lifecycle/0x81a330.txt` |
| initialization ID2 `81a259` | Clamp gain to `[0,32767]`, arithmetic shift right8, store one byte in voice creation packet | `vehicle-audio-mp3-mix-parameter-dispatch/0x81a259.txt` |
| `823804` | Voice gain `+38 = creationByte * float(890bf0)`; float bits `3c010204` are nearest f32 `1/127` | `vehicle-audio-mp3-mix-metadata/0x823804.txt` |
| `81a451` | Only changed requested targets invoke runtime control table `90bb90` | `vehicle-audio-skid-lifecycle/0x81a451.txt` |
| runtime ID2 `81a02f` | Clamp Q15 gain, multiply by float896ab8 bits `38000100` (nearest f32 `1/32767`), copy gain to child channel voices | `vehicle-audio-mp3-mix-primitives/0x81a02f.txt` |

The Rust bank player previously recalculated full Q15 gain every graph update,
including new players and unchanged targets. `audio_engine_bank.rs` now preserves
the original startup-byte quantization until a target actually changes. Raw
control words remain recorded unchanged. This correction does not change SKID.

Golden lifecycle cases: requested255 starts at0 and stays0 when unchanged;
256 starts at exactly the source f32 `1/127` and stays there when unchanged;
changing to257 uses source f32 Q15 multiplication without restarting the voice.
These are source-derived expectations, not gain tuning to the MP3.

`vehicle-audio-mp3-mix-bank-tests.log`: **7/7 pass**, including the five installed
CAR bank cases. Reproduction without Cargo build contention:

```powershell
rustc --edition=2021 --test -D warnings crates/nfsmw-drive/src/audio_engine_bank.rs -o analysis/m5/vehicle-audio-mp3-mix-bank-tests.exe
$env:NFS_MW_ROOT='D:\NFS MW\Need for Speed Most Wanted 2005'
analysis/m5/vehicle-audio-mp3-mix-bank-tests.exe --include-ignored
```

This startup quantization is a small, specific correction. It is not evidence
that it explains the approximately10dB difference between unmatched recordings.

## Actual BNKl sample metadata reaches the native float EA-XA decoder

The upstream route is now closed rather than inferred from codec names:

1. `81a52c -> 81a330 -> 81f337` starts a selected BNKl sample.
2. `823e2d` resolves the BNKl entry's relative pointer to its PT sample header.
3. `823c3e` parses that PT header using `823e83`. The parser defaults codec to10
   and allows PT patches to override it; the parsed codec is byte13.
4. `823804` copies parsed byte13 to voice byte22 and source metadata to the voice.
5. `8262da -> 81f026` builds per-channel starts/loops and a decoder descriptor;
   descriptor byte5 is voice byte22.
6. **`823691` passes descriptor byte5 as argument2 to `822c41`**, explicitly
   shown at `823708..823712`. This closes the bank-to-codec-dispatch boundary.
7. Root's independent decoder recovery closes `822c41` codec10 to family2;
   constructor table entries `9c2340/44/48 -> 827122/82701d/826e00 -> 828ed3`;
   SSE `828ce9` or x87 `828dde` produces floating samples/history. The root owns
   the stage1 engine-bank float-history correction and its separate evidence.

Exports: `vehicle-audio-mp3-mix-voice-create/`, `-bank-route/`, `-metadata/`,
`-codec-bind/`, `-final-route/`, and `-descriptor/`. This audit did not change
the SKID decoder, GIN decoding, asset selection, RPM mapping or physical engine.

## Gain, pitch and output routing: verified controls and limits

`90bb90` runtime control callbacks0..8 are:
`819fbd,819ff6,81a02f,81a0ac,81a0d3,81a10a,81a166,81a18a,81a1ae`.
Initialization table `90bbc0` is separately preserved in the words JSON.

- ID0 `819fbd` clamps to unsigned16 Q12 pitch; `81efb2` rounds
  `(sourceRate *16 /outputRate)*pitchQ12` to the backend Q16 increment.
  The host's continuous f64 linear resampling is still a backend approximation;
  no matching phase traces establish that this causes the reported timbre.
- ID2 has the verified startup/change distinction above.
- ID3 `81a0ac` updates mono pan word `+1c`, applies `81f207` for mono channels.
- ID5 `81a10a` clamps Q15, shifts8, divides by127 into route gain0, then `81f264`.
- ID6 is the cutoff path in the following section.
- ID7 `81a18a -> 81f314` remains unresolved in this audit.
- ID8 `81a1ae` maps clamped Q15 to a byte and copies to child voice gain `+5f`.
- `81d7ef`'s GIN gain normalization is `gain127 * float890bf0`; the existing
  host normalization already matches it.
- `8218a0`'s output gain incorporates voice signed short42, signed byte2b,
  voice gain38, float8c5ca8 bits38820610 (approximately`1/(127*127)`), optional
  envelopes and global master90bd14. Serialized master is1; the live game's
  configured master level was not measured.
- `81f264` sends final gain times voice route64[channel] to `822ecf`;
  `82235b` combines child gain5f/127, gain48 and pan matrix before `822ea5`.
- `81fe64` obtains per-output-channel pan-table bytes and scales by1/255
  (899dd0); `81fb87` initializes those tables from live output configuration.
  The runtime output layout and center pan attenuation are unresolved. No
  guessed center attenuation or global master reduction has been integrated.

Relevant exports: `-primitives/`, `-device/`, `-voice-create/`, `-bank-route/`,
`-metadata/`, `-final-route/`; `vehicle-audio-mp3-mix-pan-*` preserves raw
configuration candidates and bounded assembly, not a calibrated output mode.

## Original filter ID6 (recovered, not active)

`81a166` clamps unsigned16 cutoff then calls `81f2f1`. `81f026` binds that
voice context's callback+78 to `823606`. This function normalizes cutoffHz by
`outputRate * .5` (float8933d4). It calls `82615f` once per channel.

`82615f` removes the effect when normalized cutoff is at least1. Otherwise it
creates a40-byte effect, initializes it via`824f14`, and sends `824f3a`:
`[round(outputRate*normalized)<<7, outputRate<<8, 256]`.
`824f3a` stores coefficient24=`2*arg0/arg1`, coefficient20=`1-coefficient24`,
then scales each by `arg2 * float8ae820`; float8ae820 is exactly`1/256`.
The processing callback is original `824ed1`, installed by`824f14`. It invokes
the preceding effect chain before calling`826710` over the supplied PCM block.
That kernel starts with effect history1c, computes
`y = coefficient24*x + coefficient20*previous`, writes each output float,
and stores final history1c at block end. Assembly keeps the x87 accumulator
between samples, even though each PCM output is f32; rounding state to f32
every sample would not be bit-identical. `824f14` initializes history to0.
Thus for the passed arguments coefficient24 is
`2*(round(rate*normalized)<<7)/(rate<<8)`, not a guessed exponential/RC filter.
This is evidence for a specific original device filter, not permission to add a
generic low-pass to imitate the MP3. Original mode/context filter activation is
still a dependency; ordinary non-tunnel input cannot be assumed to enable it.

Exports: `-parameter-dispatch/0x81a166.txt`, `-device/0x81f2f1.txt`,
`-final-route/0x81f026.txt`, `-descriptor/0x823606.txt`, `-filter/0x82615f.txt`,
`-filter-kernel/0x824f14.txt` and`0x824f3a.txt`,
`-filter-process/0x824ed1.txt`, `-filter-dsp/0x826710.txt`.

## Original BMW audio-shifting attributes (loader staged for integration)

The loader was isolated during this audit's stage2 capture. The parent later
wired it with the ordinary shift kernel in stage3; see
[the integration and final validation](vehicle-audio-mp3-pass.md). References
to inactive below describe the audit boundary before that activation.

`tools/vehicle-audio-mp3-mix-shift.py` reproduces
`vehicle-audio-mp3-mix-selected-shift.json`, including full dense words,
schema types, sparse bytes, active counts, array strides and inheritance.

The selected reference is from **pvehicle**4e085fb3/class4a97ec8f,
sparse8ae8bee0, sole16-byte row:
`[classdb01b754,node4013b45d,flags0,threshold0]`. Original`4e4fd0` passes
pvehicle cache+200 and cached layout+208 into selection. Cache+208 is not
the physical transmission AttribRef. The selected audio-shift schema is0x58
bytes/22words. Engineaudio+30 refers to a different controller bound to
owner+10c, not the audio-shifting owner+e4; that rejected candidate is preserved
in `vehicle-audio-mp3-mix-shiftattrs.json`.

| Sparse hash | Selected payload | Consumer meaning |
| --- | --- | --- |
| f040e6b0 | one full XY Bézier64bytes | original pre-upshift curve |
| f2d90101 | one short pair `[500,220]` | amplitude500RPM, time220ms |
| 68da6275 | one full XY Bézier64bytes | final-upshift curve |
| cb89b8c8 | short pair `[200,600]` | amplitude200RPM, time600ms |
| 3e1a0db6 | uint300 | downshift RPM dip |

Array item lookup `453890` uses payload+16 for strides carrying highbit80000000,
otherwise+8; active count is the high16 header half. Existing REA evidence
`ev_ddffdef40d3e7b36cde9e11d753c0b02affda8cd41b2874d3370827ab5c94d15`
(`analysis/m1-viewer/rea/056-vltarrayitem.json`) closes this non-obvious alignment.
Original`4b3860` samples full XY Bézier at seven `t=i/6` points, scales X by
pair time and Y by amplitude, then uses native piecewise `653790`. This is
different from the Y-only player RPM Bézier, which remains unchanged.

New **inactive** `audio_shift_assets.rs` decodes the selected profile and reads
exact513i32 envelope LUT at PE VA8f1550 from the installed executable.
LUT SHA256=`fc4f1678ffd1327262f5c0ad4c8c998036afdbba97cb428cb121aa89ca9af9ec`,
FNV64=`bb5a72899f90e20b`, first32767,last0. No synthesized cosine approximation.
`load(root)` returns profile, selected IDs, provenance and LUT for the independent
inactive`audio_shift.rs` kernel. Neither module was wired into playback by this
audit, keeping stage2 gain capture separate from a later shift integration.

`vehicle-audio-mp3-mix-shift-loader-test.rs` references both actual modules:
**7/7 tests pass**, including the installed BMW profile, checked array alignment,
curve bits/signs, malformed carrier rejection and native kernel tests. See
`vehicle-audio-mp3-mix-shift-loader-tests.log`. Original shift-profile numbers
describe audio RPM/oscillator transitions; they do not alter drivetrain RPM.

## Recording comparison limits

Reference-worker measurements find similar broad1–10kHz energy fractions and a
small absolute excess above10kHz, where MP3 filtering is also a confounder.
Unmatched current/manual and reference recordings differ by approximately9.75dB
overall RMS; controls, operating states and original volume settings are not
matched. Current raw clipping was0.177% across prior scenarios, versus no exact
full-scale reference samples. These facts justify investigation of decode/mix
and shift behavior, but do not identify a calibrated master gain or invented
EQ. Root's stage1/stage2 controlled captures must report each change separately.
