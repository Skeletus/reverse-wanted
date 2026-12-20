# Original PC music and EA Trax

The standalone player reads the local PC installation's `SOUND/PFDATA/MW_Music.mpf` and `MW_Music.mus` in place. The packaged game keeps its other resources in its own data folder. The music reader checks that folder first, then uses `NFS_MW_ROOT`, `NFSMW_GAME_ROOT` or the default `C:\NFS MW 2005`. Set the first variable to your installation directory if needed. If the bank is unavailable or fails validation, EA Trax reports music unavailable and the other sound sources keep working. The package contains no music bank or substitute music.

## Controls

* Open **Settings → EA Trax**. Use **Enter** or **A** to listen to a song, including a disabled entry. Use **Left** and **Right** to set **Menus**, **Driving**, **Both** or **Off**. The garage shares the menu list. Free roam and races share the driving list. The playlist lives alongside the other player preferences and survives a restart.
* Press **F8** or the media next key to skip. The player follows the original 26-entry list in order and wraps at the end. An empty list stays quiet. Skipping a song does not interrupt a chase.
* **Settings → Audio → Music** controls both licensed songs and the pursuit score. **Master volume** still governs the entire mix. The music fades during films, loading and focus loss and drops in level during phone calls. Movies retain their original mixed audio. The four existing menu cues remain on **Effects**.

## Sources and reconstruction

The [catalog](../../crates/rockport-game/src/settings/sound/catalog.rs) follows the PC installation, including all versions credited as remixes on the disc. The installed-data test resolves the original VLT relocation records, compares each credit and default, then checks all 1,881 segments along the primary song paths through the end event `0x641f27`. Separate alternative endings between these paths are excluded.

| Local input | SHA-256 |
| --- | --- |
| speed.exe | `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c` |
| MW_Music.mpf | `15c7fdaa626940319a74965d4d68db1507475ba743d574c5aa6de214482e785b` |
| MW_Music.mus | `bb191d34c4c3ac3b5bd33a9e02049a08df13014e4fb5c8d7d07320abae1c5811` |

REA with Ghidra 12.2 provided the following static observations. Addresses are virtual addresses for the identified x86 executable, base `0x400000`. The [local evidence bundle](../../target/trax/rea-music.json) includes the following records.

| REA evidence | Observation |
| --- | --- |
| `ev_20bbee1bab651b1d64064e94cc6a551757fcf7d66d8e5409fdf645081a650db4` | At `0x5ab450`, the frontend fetches ordered field `0x737714de`, three strings at +0x1c, +0x2c, +0x0c, usage `0x58f80e5e` and event +0x30. Installed attributes resolve the fields to title, album, artist, FE/IG/AL and song event. `0x700db0` filters control with weights 0.99 and 0.01. `0x700e10` tests a half-second entry delay. |
| `ev_70dc98f6b6fea9be74465dfd2ef983a6e066c9dd8dee20e40211e9f3ecfedcf3` | `0x71f4a0` smooths inputs and posts Control. `0x71b1a0` tests a 32-unit gap, speed fractions and a 600-second timer. `0x82fe00` tests inclusive signed ranges, falling back to `0x82fd90`. `0x82ff00` follows ordered exit substitutions using the phrase's low 12-bit selector. |
| `ev_8c05a4afab3bbd2f73a812183abc6e8bb5130e8756825025ac778bd6749a3c6d` | On-demand decompilation at `0x704c00` maps states 0, 1, 2, 3 and 999 to events 10 through 14. |
| `ev_96c94e24aa1daabd0a52b627c60f42de8a52c310facfa6d9e789021c49c93502` | The handler at `0x4f0770` reads the event and suite index and looks up a key in the table at `0x8ee7e8` with 21 entries per suite. |
| `ev_e0126700692fedd12a180143c69b5c7a3ec00727d5cbb50a2db696a15eae1add` | `0x4f8830` registers Event, Control and PartUpdate and selects from four suites. |

The [score reader](../../crates/rockport-game/src/settings/sound/score.rs) follows installed phrase branches, moving and hiding parts, exit substitutions, and bridges for long chases. The first suite is randomized. Subsequent pursuits rotate among the four suites. The [game adapter](../../crates/rockport-game/src/settings/sound.rs) uses speed, proximity, police count, bust risk and pursuit state. The weighting and timing are adaptations for the current simulation. The original game has additional timers, special event overrides and per-node state. Exact transition parity has not been established. A cut phrase still contributes its scheduled duration to the ten-minute timer.

## Audio path

The [worker](../../crates/rockport-game/src/settings/sound/playback.rs) opens bounded cursors on the 533,877,888-byte MUS file. The [decoder](../../crates/rockport-game/src/settings/sound/bank.rs) reads 36 kHz EA-XA v2 groups. It retains predictor history within each stream and trims the final partial group. Song segments are contiguous in the output. A smooth gain curve blends song changes over up to 600 ms and pursuit state changes over up to 167 ms. Intensity changes use the next phrase boundary.

The steady-state data budget includes a 136,148-byte map, 20 blocks of 256 stereo float frames (40,960 bytes) and up to two 16 KiB compressed buffers during a fade. That is about 205 KiB of payload plus callback state, thread, allocator and OS overhead. The existing CPAL callback performs linear sample rate conversion and gain ramps. It never opens files, takes the request mutex or waits for the worker. This budget is independent of the duration of the recordings. Total process memory was not proven unchanged against a matched baseline.

## Local checks

The game suite covers persisted settings, navigation, streaming, callback gain and silence, all four pursuit suites, exit routing and timing. Seven full decoded streams match independent vgmstream r2168 PCM checksums. Both original-root variables should point at the same game installation when running the legacy runtime tests.

```powershell
$env:NFSMW_GAME_ROOT = $env:NFS_MW_ROOT
cargo test --offline --locked -p rockport-game -- --include-ignored --test-threads=1
cargo test --release --offline --locked -p rockport-game -- settings::sound:: --include-ignored --test-threads=1 --nocapture
cargo test --offline --locked -p rockport-runtime --lib -- audio --include-ignored --test-threads=1
```

The [gameplay tour](../../crates/rockport-game/src/tour/music.rs) is compiled only with debug assertions. Set `ROCKPORT_QA_MUSIC=1`, `ROCKPORT_MUSIC_TRACE=1` and `ROCKPORT_QA_TOUR` to a fresh absolute output directory. Use a development player with the installation or a standalone test executable alongside the packaged data. The tour creates an isolated profile and uses the actual renderer, audio device, driving physics, police and career results. It advances gameplay in fixed 50 ms steps and uses real time for audio.

The [standalone tour log](../../target/trax/run-02/tour.log) records 26 short previews, playlist edits, skips, music volume, race, garage, free roam, pursuit, cooldown, escape and music resumption. The [worker log](../../target/trax/run-02.log) shows chase control 4, 28 and 33, cooldown stream 900 and escape stream 992. The device rendered 4,471,296 frames with zero queue underruns, callback deadline overruns, device errors or clipped samples. These counters cover this audio output and test interval. The test did not audition every song end to end.

The [optimized standalone tour](../../target/trax/optimized-run/tour.log) repeated the same actions with the production optimization profile and test controls enabled only for the player crate. Its [audio log](../../target/trax/optimized-run.log) reports 3,076,896 frames, a 59 microsecond maximum callback and zero underruns, overruns, errors or clipping. The [release playlist test](../../target/trax/full-playlist.log) separately rendered all 26 tracks in order off-device and wrapped after 214,683,136 stereo frames, about 99 minutes 24 seconds including crossfades.

The [production player](../../target/trax/Rockport/rockport-game.exe) has SHA-256 `21e603423c85f78ed1a856f98dc0d9d88418b7b17581d6e092104559cffbb2eb`. Its manifest check passed. The [production log](../../target/trax/release-play.log) shows the menu and a race. Automated interaction with the visible game window was unavailable. The production folder contains the 686 manifest entries and the manifest itself, with no QA executable or music recordings.
