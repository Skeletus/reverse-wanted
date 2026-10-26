# M5 BMW sound transformation: installed configuration evidence

The retail installation contains the `tvr_cerb` **audio profile**, but no TVR/Cerbera-named pvehicle or model among the 113 original pvehicle records. Consequently these assets cannot verify the community claim that a retail TVR vehicle had shorter physical gear ratios than the BMW. Changing the reconstructed BMW ratios to imitate that claim is unsupported by this audit.

The three vehicles selecting this audio profile have different original physical ratios while sharing the same audio configuration. Their engine RPM and gear-transition histories can therefore differ without selecting different recordings. The audit also recovered a separate original audio RPM-curve field; applicability to the player depends on the original owner's class and must be established by the native investigation.

## Reproduction and source boundary

Run `python tools/vehicle-audio-transformation-assets.py`. It reads installed originals and writes `vehicle-audio-transformation-assets.json`; no Rust or original game file is modified. The report includes schemas, full typed dense fields, parent-normalized sparse fields with source nodes/offsets, all 113 pvehicle names/model bindings, all shared-profile owners, selected sound-file identities, and raw curve words.

Source `GLOBAL/attributes.bin`, 689728 bytes, SHA-256 `3d0362f2c052b2f93576852f504cb7806b14eefbf83b8531d45dc1d430ec6337`. The preceding independent carrier audit (`vehicle-audio-mapping-assets.md`) covers FE_ATTRIB, gameplay multi-containers, the identical GlobalMemoryFile copy, audio metadata directories, search bounds and unresolved runtime mutation/load order.

Dense fields are read from each compiler-emitted layout. Sparse fields traverse the original collection's parent links and retain the defining node. Non-float types and resource hashes are preserved as bytes/words rather than assigned physical or pitch meanings. Arrays preserve both original header halfwords; BMW transmission has low halfword 9, high halfword 8 and eight active entries (reverse, neutral, six forward), consistent with existing native gear-count evidence.

## Every owner of engineaudio 799fb9ea

Original pvehicle class is `4a97ec8f`; its engineaudio selector key/class is `50eab0e6`.

| Collection/node | Model binding | Audio reference | Engine/transmission references |
|---|---|---|---|
| `bmwm3gtre46` / `4e085fb3` | `BMWM3GTRE46` | local one-element `50eab0e6:799fb9ea` | each local one-element reference to node `4e085fb3` |
| `bmwm3gtr` / `cd88083f` | `BMWM3GTR` | local one-element `50eab0e6:799fb9ea` | each local one-element reference to node `cd88083f` |
| `m3gtre46careerstart` / `39dae0f8` | `BMWM3GTRE46` | inherited from parent `4e085fb3` | each local one-element reference to node `39dae0f8` |

No other original pvehicle array selects this node, including inherited arrays. All references have original reference flags zero. The audit does not infer race/street identity solely from model spelling, nor infer the supplied recording's actual active collection.

## Physical engine and ratios

Engine class `f1f5fbc7` and transmission class `07a7a3e5` are physical configurations, separate from engineaudio.

| Physical field | Schema hash | Dense offset | All three engines |
|---|---|---|---|
| Idle RPM | `9319476a` | `5c` | 800 |
| Torque-curve RPM domain upper endpoint | `c5561812` | `54` | 9500 |
| RPM limiter | `e00b01bf` | `58` | 8500 |
| Rotational scale | `ccbb0245` | `50` | 10 |

Original ratio array hash is `17144a84`, dense offset `0`; final drive hash is `ddb32b64`, offset `80`.

| Physical collection | Forward ratios 1–6 | Final drive |
|---|---|---|
| `4e085fb3` (current playable) | 4.1, 2.53, 1.67, 1.23, 1, 0.83 | 3.4 |
| `cd88083f` | 3.4, 2.085, 1.5, 1.25, 1.09, 0.91 | 3.85 |
| `39dae0f8` | 4.23, 2.53, 1.67, 1.23, 1, 0.83 | 3.62 |

These decimal displays abbreviate original f32 words; JSON retains their exact values and original source offsets. The current BMW values agree with `powertrain.rs`'s existing original-asset regression expectations. No alternate TVR engine/transmission collection is established here, so a numerical BMW-versus-TVR gearing comparison is unavailable.

## Selected audio profile and other named BMW profiles

All three shared owners resolve the identical `799fb9ea` layout and sparse modifiers. This is a single original profile named `tvr_cerb`, not a separate BMW-specific copy of that profile.

| Audio collection/node | Acceleration GIN | Deceleration GIN | Bank |
|---|---|---|---|
| `tvr_cerb` / `799fb9ea` | `GIN_TVR_Cerbera.gin` | `GIN_TVR_Cerbera_DCL.gin` | `CAR_66_ENG_MB_EE.abk` |
| `bmw_m3_e` / `45f8a988` | `GIN_BMW_M3_LagSeca_V2.gin` | `GIN_BMW_M3_LagSeca_V2_DCL.gin` | `CAR_53_ENG_MB_EE.abk` |
| `bmw_m3_c` / `43f96e04` | `GIN_BMW_M3_race.gin` | `GIN_BMW_M3_race_DCL.gin` | `CAR_51_ENG_MB_EE.abk` |
| `bmw_m3_a` / `b01b5dcf` | `GIN_BMW_M3.gin` | `GIN_BMW_M3_DCL.gin` | `CAR_49_ENG_MB_EE.abk` |

The latter three are comparison profiles, not verified alternate selections for the playable BMW. Their actual retail array owners demonstrate why names alone are insufficient: `tt` (`193a8bc8`, model `TT`) lists BMW a/c/e at indices 0/1/2; `clio` (`eb1867eb`, model `CLIO`) lists `tvr_tuscan`, BMW c and BMW e at indices 0/1/2. Array membership establishes available configurations, not the tuning index selected in a particular recording. No BMW pvehicle array here selects these BMW-named profiles.

File identity, encoding, rate, sample count, GIN recorded RPM endpoints and original bank loops are in the JSON. TVR acceleration is mono EA-XAS v0, 24000 Hz, 162173 samples, recorded RPM 1239.5–7784.10009765625; deceleration is 24000 Hz, 66376 samples, 2019–7532.89990234375. These recorded sweep endpoints must not be confused with the audio control mapping endpoints below.

| Audio field / schema hash / offset | TVR selected | BMW e | BMW c | BMW a |
|---|---:|---:|---:|---:|
| Mapped RPM lower endpoint / `3ac8b868` / `98` | 1500 | 590 | 1188 | 1248 |
| Mapped RPM upper endpoint / `a4d878ef` / `9c` | 7784 | 7933 | 6465.7001953125 | 6672 |
| Envelope lower key / `d1b4e1b2` / `60` | 2079 | 1376 | 3692 | 3732 |
| Envelope upper key / `414946cc` / `4c` | 7570 | 6783 | 6400 | 6942 |
| Idle acceleration level / sparse `38afe02e` | 0.08 local | 0.05 local | 0.15 inherited default | 0.01 local |
| Sparse integer `34beca33` | 25000 local | 18000 local | 15000 inherited default | 16500 local |
| Sparse integer `c1eddd78` | 32000 local | 16500 local | 13500 inherited default | 11000 local |
| Sparse unsigned `e3836473` | 24000 inherited default | 24000 inherited default | 24000 inherited default | 24000 inherited default |

Opaque scalar/array fields are included without inventing filter, multiplier or gear-specific semantics. Resource-GUID arrays `04935eab` and `ee501c6a` use 16-byte records; their words must not be interpreted as float pitch curves.

The existing recovered bridge normalizes filtered engine RPM using idle/limiter (`694160`), converts to the original 1000–10000 control domain, then maps through selected profile endpoints (`4c5900`). On the ordinary linear path, this gives the mathematical relation `1500 + 6284 * clamp((filtered_RPM - 800)/7700,0,1)` for all three owners. Exact execution includes original/Rust float-store precision and filter history, so this algebraic expression is explanatory, not a new replacement algorithm. Gear ratios affect how physical RPM reaches this bridge; there is no separately differing BMW-versus-TVR physical configuration to substitute here.

## Original sparse RPM-curve dependency

Schema `07e3c833` has type `a1e54784`, stride 64, count one, sparse flags `0404`. Selected TVR has a **local** definition: field file offset 472756, payload A offset 227728 (file 227856), VLT field flags `8`. No default fallback is required. `vehicle-audio-transformation-assets-curve07e3c833.json` preserves all 16 words and corresponding BMW/default fields.

| Profile | Four original `(x,y)` components, remaining components zero |
|---|---|
| TVR selected | `(0,0), (0.7553957105,0.4137930870), (0.9208632708,0.6896551847), (1,1)` |
| BMW e | `(0,0), (0.8494623899,0.6206895709), (0.9731183052,0.5862069130), (1,1)` |
| BMW c | `(0,0), (0.7262570262,0.4482758939), (0.8994414210,0.7068964839), (1,1)` |
| BMW a | `(0,0), (0.8817204237,0.6379309893), (0.9838709831,0.6724138260), (1,1)` |
| Default | `(0,0), (0.3300000131,0.2000000030), (0.75,0.6000000238), (1,1)` |

The independent native investigation identifies `4c8740` querying this field only for audio owner class 2 and `73dab0` evaluating a cubic Bernstein combination of the four **Y** components; it does not linearly interpolate the pairs and does not use X. Source exports are `vehicle-audio-transformation-native-rpm/0x4c8740.txt` and `0x73dab0.txt`. The factory/descriptor audit identifies type 2 as `EAXTunerCar` and type 3 as the separate `EAXAITunerCar`; the native report tracks the remaining upstream vehicle-role/spawn gate evidence. Integration belongs in audio conversion for the verified owner path, with original physical ratios preserved. For illustration only, the selected TVR Y curve maps normalized input 0.5 to approximately 0.5387931; this is not an invented multiplier or a change to physical RPM.

## Hypothesis status and missing work

The quoted shorter-TVR-gear-ratio history is **unsupported by this retail-asset comparison**: no actual TVR pvehicle, TVR physical engine/gearbox or development-time revision history was recovered. General ratio-to-RPM evolution is compatible with existing native physics, but does not prove the proposed historical sound edit.

Concrete audio dependencies deserving investigation are the conditional original RPM curve, owner classification, audio update/filter history, Ginsu playback-rate evaluation and the already identified engine-bank/whine layers. Their existence must be distinguished from a measured cause of the audible mismatch. No pitch offset, synthetic multiplier, physical ratio change or sample-name substitution was introduced. Original-game matched measurements are still required to identify which recovered transformation explains the recording.
