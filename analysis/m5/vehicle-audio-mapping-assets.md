# M5 BMW audio mapping: independent installed-asset audit

The static installed references still resolve the playable model's base pvehicle `4e085fb3` to engineaudio `799fb9ea`, whose original profile strings select TVR Cerbera GIN recordings and CAR66. This does **not** prove that a particular original-game recording used that base collection without runtime changes, nor that the current audio mix reproduces the original BMW. No asset-name substitution is supported by this audit.

## Reproduction and identities

Run `python tools/inspect_m5_audio_mapping.py`. It reads the installation without writes and produces `vehicle-audio-mapping-carriers.json`. The report preserves file identities, offsets, relocated references, every pvehicle/engineaudio record, candidate-key searches, and search bounds. `vehicle-audio-mapping-selected.json` is a compact projection of the relevant records.

Installed source root: `D:/NFS MW/Need for Speed Most Wanted 2005`.

| Carrier | SHA-256 | Result |
|---|---|---|
| `GLOBAL/attributes.bin` | `3d0362f2c052b2f93576852f504cb7806b14eefbf83b8531d45dc1d430ec6337` | VPAK v1; 113 pvehicle and 70 engineaudio records |
| `GLOBAL/FE_ATTRIB.bin` | `b4f78df4a83f3d36e961b43cfd635ed1750666a051260e27620cc2f254b9bcca` | VPAK v1; no pvehicle or engineaudio records |
| `GLOBAL/gameplay.bin` | `6eb317c578ab44176fa0bdd2d1b530bf4dfbae0f648980ee3af72212ae391314` | VPAK multi-container v0x110; its directory is not parsed here; full candidate-name/hash scan retained |

The header census reads the first eight bytes of all 3,090 regular installed files, with zero read errors. These are the only three files starting with VPAK. This alone would miss embedded carriers. A separate full scan of the 53,503,164 bytes of `GLOBAL` files finds an additional VPAK in `GlobalMemoryFile.bin` at file offset 896. Its entire 689,728-byte attributes payload is byte-identical to `attributes.bin`. `gameplay.lzc` contains compressed multi-container data and is not treated as an independent decoded override. Runtime load order and dynamic collection mutations remain native/runtime questions.

`FE_ATTRIB.bin` has four zero padding bytes after its NrtP relocation entries. The audit parses complete 12-byte relocation entries and checks trailing padding. It must not reject this carrier merely because `(chunk_size-8)%12 != 0`.

## Actual model, collection and parent references

The model strings below are relocated original pvehicle layout fields at `+1c`; collection names are `+24`. The words identify model bindings, without assigning race/street labels by filename.

| Node | Original collection name | Original model | Parent | Local engineaudio |
|---|---|---|---|---|
| `4e085fb3` | `bmwm3gtre46` | `BMWM3GTRE46` | `a6abc921` | one AttribRef to `799fb9ea` |
| `cd88083f` | `bmwm3gtr` | `BMWM3GTR` | `a6abc921` | one AttribRef to `799fb9ea` |
| `39dae0f8` | `m3gtre46careerstart` | `BMWM3GTRE46` | `4e085fb3` | absent locally; resolves through parent |
| `4c23eb8b` | `speedtest` | `BMWM3GTR` | `a6abc921` | one AttribRef to `6f1563c2` (`for_mus_b`) |

Two other `4e085fb3` children are `wrx_demo` (`7fb883af`) and `mustang_demo` (`f9dc5f64`); their names and other model/physics overrides must not be mistaken for ordinary BMW variants. The active Rust `Drive` uses model `BMWM3GTRE46` and powertrain node `4e085fb3`; frontend/viewer defaults are a separate choice.

For base `4e085fb3`, pvehicle record file offset is 455312; its engineaudio array A offset is 191404 (file 191532). The eight-byte array header is `(count=1,capacity=1,stride=12)`. Its sole three-word AttribRef is `(class=50eab0e6,node=799fb9ea,flags=0)`. For `cd88083f`, corresponding record offset is 457912 and array A offset 196704 (file 196832), with the same header/reference. Neither array requires filename matching.

Original node candidate `bmwm3gtre46_1` hashes to `d0aad2ce`; `jag_xk_a_eng` hashes to `19800135`. Neither has any matching 32-bit VLT-key occurrence anywhere in the three full VPAK files. This is a bounded absence result, not proof that a runtime-created alias cannot exist.

## Engine, exhaust and selected recordings

The original `engine` and `transmission` references are physics classes (`f1f5fbc7` and `07a7a3e5`); their presence next to engineaudio does not establish separate engine/exhaust sound selection. Exact VLT hashes `exhaust=58639761`, `exhaustaudio=a50090c9`, and `turboaudio=c264dd58` do not occur anywhere in the three full carriers. Other spellings or programmatically constructed structures remain possible. The native worker separately traces actual consumers rather than inferring a split from those negative searches.

Selected original profile `799fb9ea` has relocated strings:

| Layout field | Original string |
|---|---|
| `+0c` | `GIN_TVR_Cerbera_DCL.gin` |
| `+1c` | `CAR_66_ENG_MB_EE.abk` |
| `+2c` | `GIN_TVR_Cerbera.gin` |
| `+3c` | `tvr_cerb` |

The separately named `bmw_m3_e`, `bmw_m3_c`, and `bmw_m3_a` profiles and their GIN files are present, but no ordinary BMW reference recovered here selects them. Their original strings, node identities and sample metadata remain in `vehicle-audio-assets.json`; their presence is not selection evidence.

The previous implementation leaves auxiliary engine-bank players and original whine playback isolated. The independent native audit now closes ordinary DualGinsu ownership: factory `4f7f30` installs vtable `899610`; virtual `+1c` is `4dc650`, which calls virtual `+34 = 4ee1c0`. Owner `4e4fd0` invokes that update through loop `4e5268`. After GIN initialization `4edfd0`, the main `CAR_ENGINE` path allocates/registers its 26-word AEMS control packet without the secondary `+30` bank's guard. The recovered Hybrid `+38` gain is positive in ordinary operation. See `vehicle-audio-mapping-native-ginsu-vtables.json` and the native mapping ledger for executable evidence. This establishes an omitted owned/control path; actual individual bank-player audibility still depends on the compiled graph. How much it explains the user's recording remains unmeasured.

`SOUND/ENGINE/CAR_WHINE_00.abk` is an original resource for the native `CAR_WHINE` descriptor; its file identity and module/sample metadata are in `vehicle-audio-mapping-whine-bank.json`:

- SHA `f71088bef4160a7d0d9329af45d6db1012d771c2663caf9325ceb5ee5d979110`, 21,236 bytes.
- One ABKC module, one player, original BNKl index 1.
- Mono EA-XA version 2, 44,100 Hz, 34,903 samples, original loop `[0,34903)`.
- Module table `0x5c`, module data `0x1a0`, player offset `0x10c`, sound table `0x320`, embedded BNKl `0x800`, sample bytes `0x854`.

The metadata does not establish original pitch, gain, operating gate or callback inputs. Those require the compiled controller and native `4ec2f0` path, which are being traced separately.

## Additional audio-configuration search and remaining gaps

The audit scans 502 files (32,838,080 inspected bytes) across `SOUND/ENGINE`, `PFDATA`, `FXEDIT`, `MIXMAPS`, `NISREVDATA`, `SHIFTING`, `TURBO`, `EVT_SYS`, and `GLOBAL`. It searches candidate ASCII, UTF-16LE, original VLT hashes, and the repository's 33-times-byte BIN hash in both byte orders and lower/upper spelling. No candidate identifier matches were found. The 533,877,888-byte `MW_Music.mus` stream is inspected only through its 4,096-byte header; the .mpf metadata is fully scanned. Uninspected music payload cannot support a negative claim.

Unresolved: original runtime selected collection during the supplied recording; possible runtime collection clones/overrides; database load/mutation ordering; engine-bank auxiliary player roles; original whine graph and control parameters; any engine/exhaust distinction outside these exact schema names; and matched perceptual/quantitative comparison. This audit changes no Rust audio runtime, vehicle physics, camera, original asset, or map boundary.
