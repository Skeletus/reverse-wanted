# M11 · Career movies, captions and phone recordings

## Playback

Rockport Game and Rockport Editor read the supplied PC installation through the existing game root. No movie, transcript, recording or decoder is bundled with the Rust sources. The [presentation layer](../../crates/rockport-media/src/lib.rs) loads available English PAL movies, the English language table and the installed voice bank. The voice acting in the inspected speech bank is Spanish. The English PAL movies include their own English audio. The two language choices are independent.

The [Windows launcher helper](../../tools/career-media.cmd) checks explicit decoder settings, then PATH. It can also use an existing LegionSpace FFmpeg installation or a locally unpacked vgmstream CLI in `target/m11-media/vgmstream`. For a different installation, set the following variables to absolute executable paths or put the executables on PATH.

| Setting | Purpose | Tested version |
| --- | --- | --- |
| `ROCKPORT_FFMPEG` | Decode the EA container, VP6 video and stereo EA ADPCM audio from the same movie | FFmpeg 7.1 |
| `ROCKPORT_VGMSTREAM` | Decode the MicroTalk streams in the supplied speech bank | [vgmstream r2168](https://github.com/vgmstream/vgmstream/releases/tag/r2168) |

The verified Windows x64 release archive was `vgmstream-win64.zip` with SHA-256 `692d45070852a35c1fa42726aa3c9de528e44eec925d37d99b1074256b99a229`. The CLI needs its accompanying libraries. FFmpeg on the test machine rejected the voice format. The [vgmstream EA format reader](https://github.com/vgmstream/vgmstream/blob/r2168/src/meta/ea_schl.c) identifies codec 0x04 as MT10.

The [decoder adapter](../../crates/rockport-media/src/decoder.rs) feeds egui from a bounded three-frame queue. Movie audio preloads separately with a size cap. Voice playback creates one private, uniquely named short-lived ASF file because the CLI needs a seekable input, then removes the file on return. The callback uses Rockport's existing audio output and master gain. Changing the volume and muting affect this source. Movies can be skipped with Escape or the on-screen control. Phone recordings play independently of driving. The library in Career Testing Grounds includes replay controls and a read-only message archive.

## Verified inputs

| Input | SHA-256 |
| --- | --- |
| `LANGUAGES/English.bin` | `fbccd382887b18c042f24f692d4e9e247cecf5782dc0855cd0357c869d1068da` |
| `SOUND/SPEECH/copspeech.idx` | `e452ccce30d87de8f5d7983a71f8684ac6d35ecffc56d09c61e366c14146e44e` |
| `SOUND/SPEECH/copspeech.big` | `b56c3f798b15061e468aada450edbf201ee5dcc90d8445015ce42edf0909d1d6` |
| `MOVIES/storyfmv_rac01_english_pal.vp6` | `695577019881c2c7deba179fe96e489f700bc057393915482f65abfec326912b` |
| `NIS/Scene_EndingNis04_BundleB.bun` | `d123ccb4c86bdae1513f74d0bb1bfc9fd947212f16ee31f6383a6086a55ce206` |
| `GLOBAL/InGameB.bun` | `934bae4ee1a728af252d65dbabde896eac665103d152b60099b705f499fb0879` |
| `SOUND/STREAMS/NISAudio.idx` | `195a56b45afeaf18be24520a565365826618cd37d04f1dfe8d14703e6d7b455e` |
| `SOUND/STREAMS/NISAudio.big` | `01c6839b59222cb8539ed696c42db541d1b49a5f3b14f8d5d6f26005249674ad` |

* The supplied directory has 32 English PAL files. All report 1024 × 512 and 25 frames per second in the 32-byte MVhd header. The frame count at +16 matches the sum of MV0K and MV0F chunks. Fields +24 and +28 give the frame-rate ratio. The files include nine story movies and 15 opponent profiles.
* The gameplay reader supplies leading movie identifiers from field `0xf572ede8` and a trailing identifier from `0xb70268c0`. The five playable opening events map in order to `rac01`, `cro06_coh06a`, `raz08`, no explicit leading movie and `pin11`. The last one links `bus12` on exit. A final-rank speedtrap links `bla134` and `epic_pursuit` links `her136`. A literal `0` appears in an unrelated event and has no movie.
* Subtitle rows occupy eight bytes. The low 16 bits carry time, the first row contains a separate high word 0x87, and the second u32 selects a language key. Low word 0xffff terminates the list. Key 0x001a20ba clears the display. Story and rival captions resolve against the supplied English table. Ten tutorial keys do not resolve. No dialogue was invented for those keys.
* In the supplied executable, Ghidra shows a loop over 0x96 four-byte records at `0x57f4d0`. It formats a label using an unsigned byte and marks missing labels with 0xff. Function `0x549150` uses formats at `0x89b0d0`, `0x89b0e0` and `0x89b0f4` for the same identifier. Together the English and Labels tables yield 95 complete body, sender and subject sets. The reader treats carets as line breaks and applies the game's English glyph table.
* The CellCall entry in `copspeech.evt` refers to 0x1a9. The first group of the IDX, at the offset stored at +0x60, has this ID. A 12-byte header precedes 97 four-byte entries. Each starts with a big-endian sector number in units of 512 bytes, then two selection bytes. The next entry or following group bounds the recording. The first BIG group is entirely SCHl streams with 24 kHz mono speech.
* I compared the opening speech of all 97 recordings with the local language tables. The two selectors group dialogue by chapter and position. The [cue table](../../crates/rockport-media/src/cues.rs) links 78 messages to recordings. The remaining slots include a second reading of the oil warning. Labels for speech-only slots are local selection identifiers. No original text is assumed for missing labels.

## Adaptations and gaps

Exact notification timing between races is unresolved. The editor derives eligibility from the committed rank, challenge readiness, wins, heat, arrests and other recorded results. Read receipts use profile actions. A new message alert follows a successful save. The phone calls during the prologue and the escape are selected by scene context, the recorded dialogue and world triggers. The bridge call depends on the runtime opening the bridge. Replay remains available in the developer library.

Scheduling `saf25` after choosing a car, `rap30` after the first rival, opponent profiles before the first showdown race and tutorial clips on new modes is Rockport policy. The interpretation of caption times as tenths of a second fits clip durations. Playback clocks, subtitle layout, voice ducking, credits scrolling and transitions have no frame-accurate comparison with the original game. Credits use the installed UTF-16LE `CREDITS/NA_ENGLISH.TXT`.

### Bridge ending

The [ending reader](../../crates/rockport-media/src/ending.rs) joins scene key `0xeeb8bc62` from the 0x37030 record in EndingNis04 to a 0x3b210 record in InGameB. The former specifies 150 frames. The latter contains a five-second time base, a 48-byte header and 17 camera intervals of 132 bytes each. Both world-space and actor-relative camera pairs are present. The 0xe34010 chunk contains a little-endian ELF data object with a directory of 23 named motion channels for Car1 and Cop1 through Cop8. The engine reads the data section without executing anything from the bundle. The similarly named EndingNis03 is labeled as a prologue outro.

The separate NIS audio index has a group 0x4024 named by NIS_Select_End in the event table. Its five-byte selectors use big-endian 1024-byte sector units. Selection (20, 13, 0) begins at byte 118297856 of NISAudio.big. Auditioning that 17.28-second, six-channel 44.1 kHz recording revealed engine, impact and siren sounds matching the bridge sequence. That assignment is an inference. The available executable names `storyfmv_epi138`, absent from this installation. When present it plays after the bridge scene and before the installed credits.

On a saved successful escape, the editor pauses the simulation. It transforms a copy of the submitted player and available police meshes, hides the HUD and plays the camera track before credits. The actor poses use cumulative quantized deltas with rotation normalization. Shorter tracks end at the final scene frame. The recovered movement includes some sharp position changes. Timing, channel reconstruction, camera interpolation, mapping from pursuit slots to actors, the translation-only patrol’s orientation, and stretching the sequence to the audio duration are adaptations. Exact time warping, CARP events, effects, omitted actors when fewer units are resident, clipping and continuity against the original have not been verified. The fallback without a decoder uses the authored five-second track time.

The other real-time scene bundles, including pre-race and arrest choreography, remain unresolved. Missing decoders surface errors and do not change progression rules.

## Verification

Set `NFS_MW_ROOT` to the installed game directory. From the repository root on Windows, use the same decoder discovery as the career launcher. When running Cargo directly, set both decoder paths in that shell or put both executables on PATH.

```powershell
cmd.exe /d /c "call tools\career-media.cmd && cargo test --offline --locked -p rockport-media -- --include-ignored --test-threads=4"
```

All ten checks passed on the inspected installation. The movie test decoded the first 1024 × 512 frame and full soundtrack for each of 32 files, comparing the audio duration with the header frame count at 25 fps within three seconds. A separate egui test started and skipped the muted opening movie. Other checks covered malformed inputs, resampling, clip and transcript joins, chapter-to-credits reachability in the simulator and all 97 phone decodes. The bridge test validated a copy of the render frame for each of 151 samples with nine synthetic mesh IDs, read the 17.28-second duration from the audio header and advanced the clock to exercise completion. These checks do not establish full gameplay parity or audiovisual synchronization.
