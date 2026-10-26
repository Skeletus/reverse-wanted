# M5 original vehicle audio assets

**Follow-up:** [full BMW mapping audit](vehicle-audio-mapping-assets.md) and
[active CAR66 correction](vehicle-audio-bmw-mapping-pass.md). The former "debug
override" label for914618/914620 was incorrect: these globals manage a dynamic
resource-selection array. Static profile references below remain valid; the
earlier auxiliary-playback status is historical.

Source installation: `D:/NFS MW/Need for Speed Most Wanted 2005`, read only. The reproducible extractor is `tools/inspect_m5_audio_assets.py`; its full original-file identities, relocated attribute references, engine metadata, ABKC sound tables, and sample regions are in `vehicle-audio-assets.json`. No music, speech, or unrelated PCM was exported. Directory inventory is metadata only.

## Selection must follow references

`GLOBAL/ATTRIBUTES.BIN` SHA-256 is `3d0362f2c052b2f93576852f504cb7806b14eefbf83b8531d45dc1d430ec6337`. The checked VPAK parser follows section-tagged relocation records rather than treating placeholder pointer words as offsets.

Both `pvehicle` class `0x4a97ec8f` BMW records (`bmwm3gtre46` node `0x4e085fb3`, `bmwm3gtr` node `0xcd88083f`) have an explicit field `0x50eab0e6`. It is a one-element, 12-byte AttribRef array pointing to class `0x50eab0e6`, node `0x799fb9ea`, named `tvr_cerb`. That record's layout at A `0x378e8` has actual relocated string pointers:

| Layout pointer | Original resource |
|---|---|
| `+0x0c` | `GIN_TVR_Cerbera_DCL.gin` |
| `+0x1c` | `CAR_66_ENG_MB_EE.abk` |
| `+0x2c` | `GIN_TVR_Cerbera.gin` |
| `+0x3c` | `tvr_cerb` |

A separately named BMW record `bmw_m3_e`, node `0x45f8a988`, layout A `0x398b0`, references `GIN_BMW_M3_LagSeca_V2_DCL.gin`, `CAR_53_ENG_MB_EE.abk`, and `GIN_BMW_M3_LagSeca_V2.gin`. BMW records `bmw_m3_c` and `bmw_m3_a` also exist. Their names do not prove that they are active for the playable vehicle.

The ordinary selector is now traced: initializer `4c9cb0` → `4d5a90` → `4d21f0` (query field `50eab0e6` and its actual array count through `452d40`) → `4d5a10` (final index is clamped to count minus one) → `454810(field,index)` → `4d23f0`/`452430` → `456050` → cache AttribRef `+214`. Both BMW arrays contain one element, so index zero is selected regardless of the tuning branch. This establishes the installed ordinary BMW mapping to `tvr_cerb`; no filename inference is needed. Bounded exports are in `vehicle-audio-assets-selection/`. Globals `914618`/`914620` are dynamic resource-selection array data/count, not a proven debug override. The owner-specific first-resident-key substitution at `4b9cd0` is not emulated and its recording-time key was not observed. `load_bmw_profile` follows that verified ordinary reference; `load_engine_profile` supports an explicitly selected original node for analysis or verified overrides.

## Engine recording format

Original `.gin` files begin `Gnsu20\0\0`. All values are little endian. Header `+8/+0c` gives the RPM domain, `+10/+14` the two table interval counts, `+18` the sample count, and `+1c` the sample rate. Data begins at `32 + 4*(A + B + 2)` bytes. Each table contains its interval count plus one entries. Acceleration RPM maps increase; deceleration RPM maps decrease. Cycle-to-sample maps increase in both.

| Resource | Hz | Mono samples | RPM domain | A / B intervals |
|---|---:|---:|---|---|
| TVR Cerbera acceleration | 24000 | 162173 | 1239.5–7784.1 | 50 / 235 |
| TVR Cerbera deceleration | 24000 | 66376 | 2019.0–7532.9 | 50 / 95 |
| BMW LagSeca V2 acceleration | 32000 | 152278 | 1547.1–7933.9 | 50 / 191 |
| BMW LagSeca V2 deceleration | 32000 | 95734 | 1376.4–6783.8 | 50 / 87 |

These are recorded sweeps for the native Ginsu grain synthesizer, not ordinary looping clips. `4e1350` consumes the RPM-to-sample table, `4e14c0` consumes cycle/sample differences, and the parent audio ledger tracks the active scheduler. Playing the entire sweep in a loop would discard original behavior.

The GIN decoder is now tied to original `speed.exe` SHA `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`, routine `4e1070`, exported in `vehicle-audio-grain-xas/0x4e1070.txt`. EA-XAS v0 uses 19 bytes for 32 samples: two signed history samples, a predictor, a residual-table index, and 30 signed nibbles. Original coefficient tables `8efe10/20` and the full 256-word residual table `8efe30` are preserved in `vehicle-audio-assets-xas-residual-table.json` and the parent XAS exports.

Original history is floating point. The port preserves each original f32 sample store and the retained wide first result within each high/low nibble pair (`4e1114 FST`, `4e1124 FMUL`). It does not clamp or truncate predictor history. Residual rows 13–15 are zero, matching original bytes. f64 intermediates approximate x87 extended precision; bit-exact x87 parity is not claimed. Ginsu's subsequent `4e1740` grain read owns ties-to-even PCM rounding and saturation. Decoder output stores normalized floating samples, and the audio grain reader must apply that conversion at the original boundary.

## Tire and bank resources

The supplied PC banks use `ABKC` containing `BNKl` version 5 and `PT\0\0` variable sample headers. The focused bank decoder supports original mono PC version 2 EA-XA with 28-sample ADPCM frames and the `0xee` PCM escape (big-endian signed history and samples). Unsupported codecs, platforms, extended patches, and multichannel banks fail explicitly. This compatible bank decoder is corroborated by the public vgmstream format implementation; native numerical parity of this separate bank codec remains unmeasured.

Sample-rate patch `0x84` defaults to 22050 Hz on PC; sample count is `0x85`, loop start `0x86`, loop last sample `0x87`, and channel offset relative to the embedded BNK is `0x88`. Loop end becomes a half-open boundary by adding one to the original last sample, as the original bank format requires. Empty BNKl index zero is preserved as empty, rather than renumbering live samples.

All four skid banks contain the same five mono 36000 Hz samples and native full-sample loop regions:

| Original BNKl index | Samples | Duration, seconds | Loop, half open |
|---|---:|---:|---|
| 1 | 49407 | 1.3724167 | `[0,49407)` |
| 2 | 38510 | 1.0697222 | `[0,38510)` |
| 3 | 38032 | 1.0564444 | `[0,38032)` |
| 4 | 89760 | 2.4933333 | `[0,89760)` |
| 5 | 66147 | 1.8374167 | `[0,66147)` |

`SKID_BIG_MB.abk`, `SKID_SML_MB.abk`, `SKIDS_DRIFT_BIG_MB.abk`, and `SKIDS_DRIFT_MED_MB.abk` are identical except for one byte at file `0x28067`: respectively `0x40`, `0x30`, `0x60`, `0x50`. It is in the trailing bank identification area; this inventory does not assign its runtime meaning. In particular the controller code, sample metadata, and PCM are identical, so bank names do not identify different sample content or justify arbitrary gain changes.

The bank contains actual compiled x86 controller code, file `[0xb4,0xc30)`, and its module data begins at `0xc30`. Read-only bounded disassembly is `vehicle-audio-assets-skid-controller.asm.txt`. Before native loader relocation, E8 immediates are primitive import indices, not valid relative call addresses. A decompiler following those raw destinations would produce invalid evidence. The controller's one module has seven players sharing sound table `0x1ad0`, whose entries select BNKl indices 1–5. Primitive imports and signal propagation must be resolved before assigning a specific material, squeal state, pitch, or gain to a sample. The separate skid-controller work tracks those dependencies.

`CAR_53_ENG_MB_EE.abk` and `CAR_66_ENG_MB_EE.abk` each provide eight original 22050 Hz engine bank samples. Metadata and full original loop regions are in the JSON; the inventory does not relabel them as idle, limiter, or shift samples without controller evidence. Original transmission/whine, shift, road-noise, wind, and turbo filenames are inventoried without unrelated decoding/export.

The existing physics fallback surface is collection node `90a4d09a`, class `fb111fef`. Its original audio-class field `d377b339` is sparse and has no local override; it inherits integer zero from `default` (`eec2271a`). `fallback_surface_class(root)` resolves that value through checked VLT inheritance. This establishes the audio class of the existing fallback; it does not recover each original road triangle's material identity. That temporary surface adapter must remain explicit in active playback documentation.

## Implementation and checks

`crates/nfsmw-drive/src/audio_assets.rs` provides bounds-checked read-only GIN, ABKC/BNKl, and vehicle attribute loaders. It allocates decoded recordings before realtime playback; the audio callback does not perform file I/O or decoding. This module changes no vehicle physics, transmission, steering, suspension, camera, or world boundaries.

Five focused tests passed, including installed original assets (`vehicle-audio-assets-tests.log`): signed nibble/header order; original fractional predictor-history preservation; native high-shift zero rows; original BNKl index, PCM escape, and loop semantics; bounded malformed input; and actual BMW default/named references with acceleration/deceleration seek maps and skid samples. The standalone original-asset metadata probe is retained in `vehicle-audio-assets-probe.rs` and `vehicle-audio-assets-decoder.log`.

Public decoder format references corroborate file framing; they do not establish Most Wanted's realtime mixing or vehicle state mapping: [GIN](https://github.com/vgmstream/vgmstream/blob/master/src/meta/gin.c), [XAS](https://github.com/vgmstream/vgmstream/blob/master/src/coding/ea_xas_decoder.c), [ABKC](https://github.com/vgmstream/vgmstream/blob/master/src/meta/ea_schl_abk.c), [BNKl/PT headers](https://github.com/vgmstream/vgmstream/blob/master/src/meta/ea_schl.c), [EA-XA](https://github.com/vgmstream/vgmstream/blob/master/src/coding/ea_xa_decoder.c).

The separate native/skid ledgers now recover ABKC relocation, primitive dispatch and the seven-player skid controller, and their ports drive playable tire audio. The subsequent BMW mapping pass integrates the original CAR66 eight-player graph. Remaining asset questions include runtime resource substitution outside ordinary BMW selection, whine/secondary events, road-material routing, codec bit parity, and original resampling/mixing. Active playback integration and recording comparison results belong to the main vehicle audio report. No exact audio fidelity is claimed from asset decoding alone.
