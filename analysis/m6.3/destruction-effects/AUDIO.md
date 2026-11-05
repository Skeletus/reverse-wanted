# Original environmental audio

The original Effects -> Stitch descriptor -> AEMS event -> collision bank -> embedded sample identity chain is recovered. Matched original-game playback parity and the complete original positional collision-channel policy remain unverified. Isolated decoder/controller tests do not by themselves prove live gameplay integration.

## Native evidence

Target speed.exe SHA256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. Read-only bounded Ghidra exports/instruction listings are in audio/. **Invalid exploratory interior seeds** exports/0x4c42e0, exports/0x4c76c0 and exports2/0x4ca910 must not be used as function contracts. Correct entries are4c42f0,4c7650,4ca920.

| Address | Recovered contract |
|---|---|
|4c42f0|Registers8003b500; pairs20-byte3b502 with following3b503 items; overwrites serialized header+16 pointer|
|4bfce0 /45d380|Append category list / zero-based list ordinal lookup; these are not sample IDs|
|4c3e80|Chooses intensity array, cycles descriptor ordinal, stores inherited gain|
|4cf520|Builds one wrapper per item; bounded25 combined queue/active policy, incomplete priority reconstruction|
|4c7a00|Creates packet only when wrapper event pointers+8/+c/+10 all zero|
|4ad8a0|Ten-i32 collision packet; metadata8f0340 names AEMS_StichCollision, ID1f9a344f|
|45d9a0 via4aecf0|Original bounded random state transition|
|81a451|Player remaining/elapsed source sample time outputs in milliseconds; constant894200=1000.0|
|4ca920|Audio enabled, nonzero effect reference and listener-distance<=100 admission|
|4ba050|Minimum Euclidean distance to up to two listeners, not squared distance|

GLOBAL/InGameB.bun has containers at856272/934544/943040, sizes78256/8488/2328. Category0/1/2 counts608/90/22. Preserve per-category encounter order across containers. The bounded format decoder validates pairing and lengths; audio/registry-raw.json records category0 only.

## Verified sound identities

Executable literal8ab3a0 names Effects classEBCEE74C. Cone-car CBC86BBA and cone-world C8BF234B (dense classFBFFB107) use these arrays:

|Effect|Intensity0|Intensity1|
|---|---|---|
|cone_hit_car|167,168,169|170,171,172|
|cone_hit_world|173,174,175|176,177,178|

Inherited fcc8e754 gain is[23000,27000,27000,27000]. Intensity is trunc((leading-nonempty-array-count-1)*clamped-owner-severity+0.5). Shared counter913c3c increments before modulo selected array count. This does not justify an invented velocity threshold.

`sfx_glass_shatter` EffectsA816216E refers to FBFFB107/5F2F4074, first descriptor array[111,112,113], inherited gain[32767;4]. Ordinal111 selectors78,86,87,78,87,85,39 have delays536,414,305,188,117,66,0ms. Ordinal112 selectors78,84,87,84,87,84,87; ordinal113 selectors78,78,87,84,87,87. Original item records supply pitch/ranges/delays; multiple layers are intentional.

Category0 resolves uniquely to SOUND/IG_GLOBAL/Stich_Collision_MB.abk (event ID at0xbda90). Its171 table entries map selector n to embedded BNKl index n+1. Cone ordinal167 selectors67,64 become samples68,65;168 selector61 becomes62;169 selectors64,133 become65,134. Ordinal167 itself is not an ABK sample.

World_OneShotEffect callback786c40 invokes779430; registry913be4 compares event+34 class. Static8eeaf8 stores FBFFB107->4ca920; sibling8eeaec stores11b47832->4ca830. Glass therefore reaches the collision audio pathway through its verified dense class. Source instructions and data are retained in exports6..8.

## Packet and bank implementation

`audio_environment_event.rs` requires explicit owner gain, pitch offset, pan, raw-control7 and RNG seed. Unsupported categories fail without RNG mutation. Item words: packed selector/category0, gain1, pitch2, delay3, pan4, gain-random-range5, signed pitch-random-range6, uninterpreted flags7.

RNG returns old-state modulo range; s=old XOR1d872b41; t=s XOR(s>>5); new=(t<<27) XOR t XOR s. Zero range neither advances nor divides. Gain subtracts random value before wrapping Q15 owner multiplication. Pitch subtracts random value bounded by abs(signed word6), scales by(4096-ownerPitchOffset)/4096, truncates toward zero (7c4b80), then clamps. Pan uses original signed remainder. Packet=[0,selector,gain,pitch,pan,delay,32767,ownerRaw7,25000,0]. Global RNG initialization and sharing schedule remain unresolved.

`audio_environment_bank.rs` interprets only the verified finite graph, never native code. Exact code9c..2a0 and data2a0..554 fingerprints guard incompatible banks. Graph base18, player194, seven controls,90 operations/29 primitive calls. AEMS primitive11 timer and12 selector are819b49/819b90. Existing BMW controllers are unchanged. Player remaining-time outputs are necessary: zero stubs prematurely shut down the graph in its start tick. Duration comes from original decoded PCM; generation-checked host source progress/completion supplies the native callback contract. Graph time is distinct from PCM progress.

## Explicit host playback adapter

`audio_environment.rs` provides32 atomic queued requests, up to8 layers per request and64 preallocated voices/controllers. Queue and voice admission are all-or-none. Contended producers reject immediately. These limits are host policy, not the original shared25-entry scheduler. Callback processing performs no file access, locks or allocation. Existing BankVoice decodes/transports original PCM; original graph owns sample selection, delays, pitch/gain and completion. Pause freezes graph and PCM progression; reset discards voices/queued requests. Master gain belongs to enclosing runtime output.

`GlassAudioProfile` reads installed EffectsA816216E, validates FBFFB107/5F2F4074, resolves the original descriptor array and inherited gain and joins registry data. It rejects extra intensity bands. Preincrement cycling selects112 first after an isolated session reset. Seed/counter isolation is a host deterministic policy; interleaved original global consumers are not reproduced. prepare_glass requires explicit strength, owner controls and stereo gains, applies original inherited gain, and does not invent spatial parameters.

Native4ef7f0 obtains owner controls from packed collision-controller channels and applies4ea620 to pitch. If a live caller supplies neutral pitch_offset0/pan0/raw-control7=0 or host positional attenuation, these must be labeled **provisional host adapter choices**, not recovered original defaults. Original mapping and graph playback can be supported while spatial fidelity remains unresolved.

## Validation and gaps

Focused command `cargo test -p rockport-runtime --lib audio_environment -- --include-ignored` initially passed6/6 on2026-10-31 (before adding the host renderer/profile tests); audio/controller-tests.log retains that run. It covers cone selector mapping, single generation, completion, reset, source mutation rejection, packet clamps/truncation and RNG. Consult final validation logs for later integrated tests.

Outstanding: full original collision-controller severity/attenuation/pan/pitch updates; original priority/voice eviction; complete filter flag semantics; shared RNG/counter ordering; matched original-game recordings. Wrapper duplicate suppression is verified, but host event admission and pause/step/stop require runtime validation. Offline sample captures are not gameplay captures. No unrelated replacement sound is used to fill unresolved mappings.

Final isolated-audio validation:9/9 focused tests passed, including installed original glass source join, descriptor cycle/reset, original PCM rendering, frozen paused clocks, natural voice completion and reset. See audio/renderer-tests.log. Strict `cargo clippy -p rockport-runtime --lib -- -D warnings` passed (audio/clippy.log). `cargo run -p rockport-runtime --example m63_glass_audio_probe -- analysis/m6.3/destruction-effects/audio/captures` succeeded.

Offline captures are48kHz stereo IEEEfloat WAV, eight seconds each, source cycles112/113/111. Their peak amplitudes are0.8652036,0.59251964,1.006322; all voices complete. The third source sum intentionally remains above1 in the float file; no normalization or clipping masks original layer levels. Exact original packets and explicit fixture owner/stereo controls are in captures/offline-capture.json. These are source-correct offline fixture recordings, not gameplay or original-game parity recordings.

Scripted SFX strength must use EPlay action word3 (clamped0..1), not BMW collision speed. Native63aa10 initializes[0,scalar,0], optionally rotated by marker. The glass profile now loads inherited15e6552f and exposes strength_for_magnitude using native768980's polynomial. See PARTICLES.md for marker/eligibility and source/fragment distinctions.
