# M13 player storage and acceptance report

## Delivery

The [player folder](../../target/m13/release/Rockport/) contains 687 files totaling **2,907,947,650 bytes**. Run [rockport-game.exe](../../target/m13/release/Rockport/rockport-game.exe) directly or extract the [2,856,696,985-byte ZIP](../../target/m13/release/Rockport.zip) into an empty folder. Keep the hidden .rockport directory alongside the executable. The player defaults to %LOCALAPPDATA%\Rockport\profiles for settings and saves. Existing checkout profiles stay in place. Set ROCKPORT_PROFILE_DIR explicitly to use a different save folder.

The release directory also contains [machine-readable measurements](../../target/m13/release/sizes.json) and the [64,540,672-byte PDB](../../target/m13/release/symbols/rockport_game.pdb) outside the ZIP. Sizes below use decimal bytes summed over file lengths. Actual allocated blocks depend on the target filesystem.

| Artifact | SHA-256 |
| --- | --- |
| ZIP | 0824da22022a29802aae7a0cbb8b4ad0ea64a469e9923e710d4514925eeee341 |
| Player EXE | f03798663b3aac0e37dcd55b33c35476317a499c53933c383973dca26a8c8045 |
| Reconstructed world stream | 0fb369d58b681568897188752bc47df5d93a193317996af377f13c7df5ad806b |

## Baseline and scope

The [pre-change inventory](../../target/m13/before.json) covers the checkout, installed PC data and remastered environment. No separate 110 GB build was found in the supplied workspace. At intake target/release contained build directories and no player EXE. The existing launcher built an executable and read external data. The checkout initially measured 8,466,450,320 bytes. The saved inventory includes the new 2,400-byte audit script. It lists every file, extension totals, the 30 largest files per root and SHA-256 duplicate groups. Checkout hashing skipped unique file sizes. The full local data and environment were hashed.

| Checkout area | Bytes before | Distribution decision |
| --- | ---: | --- |
| analysis | 5,455,753,156 | Excluded. Includes 104,408,960-byte and 92,900,529-byte analysis snapshots, telemetry, captures and reference audio |
| .git | 1,957,316,895 | Excluded, including a 1,087,405,892-byte pack |
| .rockport | 673,458,123 | Only the verified environment inputs are eligible |
| tools | 172,418,773 | Build and analysis tools stay in development |
| crates | 121,960,825 | Compile the player dependency graph only |
| target | 83,173,539 | Rebuild the player. Exclude incremental products, examples, editor, tests and symbols |
| docs | 1,277,497 | Excluded |

The checkout contained 952,894,572 redundant bytes across 1,715 duplicate groups, including two copies of a 50,561,055-byte placement table. It had 77,893,632 bytes of PDBs and 366,362,820 bytes of WAV files. These are overlapping classifications. No checkout directories were counted as player savings. The original data contained 296,874,669 redundant bytes in 145 groups. The environment contained no duplicate whole files.

The broad comparison uses the whole PC data tree (3,789,878,600), the 31-file environment (673,101,797) and a freshly rebuilt ordinary release EXE (35,796,992). This **4,498,777,389-byte** reference exceeds the files the old player actually opened. The new install is 35.36% smaller than this reference. Compared to the exact allowlisted source inputs (3,737,488,118 bytes, including the numeric-table donor), the complete install is 22.20% smaller even after adding the EXE and decoders. Neither percentage measures a 110 GB installation. ZIP saves another 1.76% over the installed bytes.

| Data area | Original bytes | Installed bytes | Method |
| --- | ---: | ---: | --- |
| Movies | 1,686,176,456 | 1,396,031,440 | All 69 logical files retained through 53 distinct VP6 streams. Sixteen Spanish variants match their English counterpart byte for byte and use the existing locale fallback |
| Audio | 900,706,455 | 358,655,321 | Preserve engine GIN/ABK, shift and spatial data, speech and NIS banks. The original M13 build omitted music. The current [music reader](MUSIC.md) streams the bank directly from the PC installation. |
| Environment | 673,101,797 | 603,556,608 | Native BC channels unchanged. Compress the fallback channels losslessly |
| Tracks | 621,656,659 | 184,476,375 | Preserve main track, world stream and MINI_MAP.BIN. Exclude 87,357,787 bytes of unreferenced track maps and helpers |
| Vehicles | 390,153,664 | 219,319,925 | All 344 carriers including 292,917,824 bytes of geometry, 20,226,304 of textures and 76,664,320 of vinyls |
| Legacy frontend | 63,192,835 | 0 | The Rust menu uses its own renderer, original global assets and language data |
| Global | 53,503,164 | 45,061,406 | Keep runtime carriers and HUDs. Exclude redundant LZC forms of gameplay, GlobalB and InGameB plus unused demo and split-screen files. Includes the new numeric table |
| NIS | 40,403,632 | 40,403,632 | All 87 scene bundles preserved |
| Languages, credits, subtitles | 4,142,424 | 3,620,348 | Language tables, captions and credits retained |
| Player, codecs, notices and manifest | — | 56,822,595 | Player EXE, FFmpeg, vgmstream, accompanying libraries, notices and manifest |

Unreferenced means no consumer found in this player's source and selected tests. The input list conservatively keeps all car carriers and NIS bundles, including empty placeholders. Whole-file duplicates in named sound banks and credits remain available at their named paths. No original source data was deleted. The package excludes the old executable, injected DLLs, installer, support materials, scripts and editor. The cook reads 12,690 bytes of versioned table records from a SHA-pinned data revision to supply native handling, steering, camera and audio lookups. No executable code is needed from the old game at launch.

## Storage design

* [RPK1 reader](../../crates/nfsmw-formats/src/pack.rs) and [cook](../../tools/player-archive.mjs) preserve logical offsets. The 532,663,556-byte world stream is now 182,841,059 bytes (2.91×). It has 720 directory entries including shared resources and 25,788 independently indexed blocks. The precomputed first-owner directory maps 19,813 solid keys and 3,101 texture keys. A shared immutable index serves independent readers. Sector selection, mesh parsing and GPU handoff keep the existing streaming worker.
* SHA-256 identifies identical blocks within each archive. Reused raw blocks account for 3,660,728 world bytes and 131,072 vehicle bytes before compression. The vehicle archive has 3,138 blocks (1.78×). Runtime checks the index digest, range bounds and decoded page CRC. Each cursor retains one decoded page and compressed scratch space. Cooked pages are at most 128 KiB. No whole archive is expanded into a runtime cache. Some initial loading and metadata reads remain synchronous.
* Zstandard level 6 is used when it saves at least 5% on eligible blocks. The 32 material layers retain 2,048-pixel BC7 sRGB base color, BC5 normals and BC7 packed material maps with mip chains. The 536,870,400-byte GPU-native set bypasses recompression. Non-BC hardware keeps its existing 512-pixel fallback, reduced from 134,215,680 to 64,670,491 bytes on disk. Nine GLB props remain intact. Native texture, mesh, audio and movie payloads preserve original samples, resolution, offsets, loop points and mip data. No new lossy transcodes or precision changes were applied.
* The production profile uses optimization level 3, ThinLTO, eight codegen units and a separate MSVC PDB. The new executable is 368,128 bytes larger than the ordinary baseline with a different feature set. This comparison cannot isolate the effect of LTO. The player reads its own data folder and bundled decoders regardless of the original root environment. The development launcher and editor retain loose-file support.
* The [build script](../../tools/build-player.mjs) checks the pinned inputs and decoders, uses an empty output directory, compares decoded resources and the allowlist, runs the player integrity check and exercises drive startup before creating the ZIP. The checksums detect damage. Distribution authenticity still requires a trusted external digest.

## Acceptance evidence and remaining risks

The [second packaging run](../../target/m13/repro.log) produced the same ZIP digest on this machine with the same cached toolchain and inputs. Each build used a fresh distribution folder. A separate clean compiler installation was not tested.

The ZIP was extracted to a fresh Windows temporary directory outside the checkout. The original game environment variables pointed to a nonexistent directory for the production launch. The actual EXE passed --verify-install, opened the [Rockport window](../../target/m13/release-launch.txt) and reported [32 remastered surfaces at 2048 with BC enabled](../../target/m13/production-renderer.log). The production code resolves assets and decoders relative to its own executable. The OS could still read the repository and system caches. No separate VM or OS-level filesystem isolation was available. Tests and QA tours ran against the extracted data with isolated profiles. Temporary extra installations were removed after validation.

| Check | Result and scope |
| --- | --- |
| [Archive test](../../target/m13/archive-test.log) and [resource audit](../../target/m13/integrity.log) | Random seeks, shared payload, EOF, invalid seek, damaged index and damaged payload passed. Decoded world, vehicle and fallback channels matched pinned source hashes. Every other retained asset and decoder matched its expected digest. |
| [World sweep](../../target/m13/verified/world.log) and [loose comparison](../../target/m13/loose-final.log) | All 605 spatial sectors loaded with collision. Sector IDs, mesh counts, triangle counts and the decoded stream hash matched. All 89 racer, civilian and police definitions plus the helicopter assembled. |
| [Garage](../../target/m13/verified/rockport_assets.log) and [player](../../target/m13/release-game.log) | All 32 dealer catalog fingerprints matched, including 20,256 store rows, 2,648 backroom rows and 502 upgrades. Rows can overlap. All tuning stages, GTI exterior sweep, ten gauge styles and 183 fleet configurations checked. Every possible visual combination was not rendered. |
| [Career and police](../../target/m13/verified/rockport_runtime.log) | 187 saved career transitions, 37 showdowns and 130 simulated wins. Intro driving, pursuits, escapes, rewards and save conflicts exercised. The autonomous intro pilot stayed at Intro(0) after losing. Progression tests inject outcomes and do not constitute an end-to-end human playthrough. |
| [Race sessions](../../target/m13/verified/racing.log) | Sprint, circuit, lap knockout, speedtrap, drag and tollbooth were started and stepped. Coverage includes traffic and police. The test does not complete every race. |
| [Media](../../target/m13/verified/rockport_media.log) and [cinema list](../../target/m13/cinema.log) | 97 phone decodes, 32 English film frame and soundtrack tests, localized selection, ending frame checks, captions and skip. All 53 unique movies decoded to a null sink on the preceding package with the same SHA-pinned movies and decoder. Engine splices, shifts, weather loops and pauses passed. Both layouts log the existing CAR_34 auxiliary controller limitation. Its GIN voices remain active. No listening panel was performed. |
| [Renderer](../../target/m13/verified/nfsmw_render.log), [GPU](../../target/m13/release-gpu.log) and [tour](../../target/m13/release-tour/tour.log) | Solar grading, wetness, weather fronts, precipitation pipeline and pursuit HUD passed. Thirty checkpoints cover menus, settings, profile creation, play, pause, resume, garage, map, pursuit and exhibition. No sustained full day/night cycle or long-session soak was run. |
| [320 km/h CPU stress](../../target/m13/final-stress.log) | 4,692 m along the road network in 52.78 s, 3,168 samples, 149 loads and 125 evictions. Zero failed sectors and zero samples without an active sector. Some requested work remained pending in 517 samples. Peak resident accounting was 402,563,692 bytes. Poll p99 was 2.138 ms and the worst was 6.077 ms. Synthetic route motion and immediate visual acknowledgements isolate the CPU worker. This does not measure GPU rendering at that speed. |

### Performance

Windows, NVIDIA GeForce RTX 5060 Laptop GPU, driver 621.47, 1280 × 720. [Measured results](../../target/m13/metrics.json) come from optimized QA builds with debug assertions enabled only for the host tour. World GPU timestamps exclude the UI and presentation. NVIDIA memory and utilization samples are device-wide. Host frame intervals are not display scanout times.

| Windowed drive with 60 FPS cap | Loose | Release assets |
| --- | ---: | ---: |
| Drive intervals | 3,595 | 1,529 |
| Mean FPS / slowest 1% FPS | 59.98 / 54.61 | 60.00 / 55.16 |
| p99 / worst interval, ms | 17.34 / 24.31 | 17.50 / 20.59 |
| Intervals above 25 ms | 0 | 0 |
| Mean host frame / world GPU, ms | 9.99 / 2.16 | 8.11 / 2.17 |
| Peak working set / adapter memory, MiB | 1,056 / 1,531 | 1,134 / 1,498 |
| Peak GPU utilization | 44% | 44% |
| CPU seconds / sampled wall seconds | 50.27 / 76.71 | 23.73 / 40.50 |

The loose real-time pilot timed out. The final [windowed pilot](../../target/m13/release-camera/tour.log) reached 153 km/h and saved the award. Run lengths and trajectories differed. An intermediate packed run also missed the objective. CPU totals and frame rates in this table cannot isolate the effect of packaging.

The [matched loose drive](../../target/m13/matched-loose/tour.log) and [matched packed drive](../../target/m13/matched-packed/tour.log) ran back-to-back with the same QA binary. Both reached 116 km/h at tick 3,000 and 146 km/h at tick 3,552, published 49 sectors and reloaded the award. This offscreen driver pauses its simulation clock for streaming and bypasses VSync.

| Matched offscreen run | Loose | Release assets |
| --- | ---: | ---: |
| Trace start to first drive interval, s | 4.079 | 5.541 |
| Mean sector worker / p95, ms | 29.18 / 95.18 | 31.42 / 101.60 |
| Mean host frame / world GPU, ms | 6.52 / 2.09 | 6.91 / 2.10 |
| p99 / worst interval, ms | 11.22 / 24.84 | 11.28 / 30.63 |
| CPU seconds / sampled wall seconds | 22.47 / 17.37 | 25.72 / 18.77 |
| Peak working set / device memory, MiB | 1,493 / 3,661 | 1,670 / 3,954 |

Precomputing the resource directory reduced the observed packed first-drive time from 7.43 s to 5.54 s across runs. The remaining 1.46 s gap, higher working set and one offscreen interval above 25 ms prevent a performance-parity sign-off. The separate full-world CPU sweep averaged 7.00 ms loose and 6.91 ms packed per sector. Its p95 rose from 17.94 to 19.11 ms. Background load, cache warmth and clock changes were uncontrolled. No claim of zero stutter follows from these short runs.

## Reproduction

From the checkout on Windows with Node 26, PowerShell 7, the Rust MSVC toolchain and the pinned data revision, run the following. Use fresh release and test directory names. The helper locates this machine's FFmpeg and verifies the pinned vgmstream download if absent. The exact decoder set and data revision are defined in [player-decoders.json](../../tools/player-decoders.json) and [player-inputs.json](../../tools/player-inputs.json). A different data revision requires reviewing those hashes and the table layout.

```powershell
$env:NFS_MW_ROOT = 'C:\NFS MW 2005'
cargo fetch --locked --target x86_64-pc-windows-msvc
pwsh -NoProfile -File tools/build-player.ps1 -Name candidate
node tools/verify-player.mjs target/m13/candidate/Rockport
cargo test --release --locked --offline -p nfsmw-formats --test player_archive
cargo test --release --locked --offline --no-run -p rockport-game -p rockport-media -p rockport-runtime -p rockport-assets -p rockport-world -p nfsmw-render --lib --bins --test racing *> target/m13/test-build.log
pwsh -NoProfile -File tools/player-check.ps1 -Player target/m13/candidate/Rockport -Report target/m13/candidate-checks
cargo run --release --offline --locked -p rockport-world --example player_stream -- target/m13/candidate/Rockport/data
```

For QA only, compile the tour with `cargo rustc --release --locked --offline -p rockport-game -- -C debug-assertions=yes`. Run [player-benchmark.ps1](../../tools/player-benchmark.ps1) with a fresh -Name and -Camera. Add -Present for the real-time drive, or omit both switches for the menu tour. Set -Player to a fresh extracted folder for the packaged run. The production executable has no tour hooks.
