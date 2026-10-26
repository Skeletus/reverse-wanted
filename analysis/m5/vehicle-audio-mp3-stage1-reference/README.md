# M5 MP3 reference after stage1 decoder correction

This reruns `tools/measure_m5_mp3_reference.py` against all eleven completed `vehicle-audio-mp3-stage1-decoder` captures. The entire MP3 is decoded at its native44,100Hz stereo rate with no amplitude normalization or manual delay correction. Reference provenance, timestamp limitations and inability to perform subjective listening remain as documented in `../vehicle-audio-mp3-reference/README.md`.

Full reference PCM SHA256 is unchanged: `dcd2037a2281cc72c37e06ff3d00e283c408ba021da006c27ec985aaa6a9c07d`. Source MP3 SHA256 remains `7278afe8044c7441cdcc0cef4ea37340702826d9a5f17d5b903692233042a991`. All39.7463946s were decoded and measured again. Full waveform, spectrum,100ms trace, eight contiguous excerpts and all11 fixture descriptors are retained here. The reference has no original RPM/gear/throttle telemetry.

The controlled comparison in `../vehicle-audio-mp3-stage1-comparison` verifies **all230 shared control fields identical across6,420 rows**, excluding only PCM peak/clipping. Physics, all wheels/suspension, filtered/mapped RPM, Ginsu envelopes, transmission and engine-bank/SKID commands remain identical. This isolates the decoder change's output effect; no pitch, EQ, gain or physical adjustment is applied.

Manual8s mix RMS changes -8.66147→-8.65817dBFS (+0.00330dB). Its relative1–4kHz power changes13.2399%→13.2292%;4–10kHz changes2.1019%→2.1001%. These small whole-mix descriptor changes do not establish a large timbral transformation or subjective improvement. MP3 whole-mix RMS remains -18.4143dBFS with13.3591% in1–4kHz and2.0536% in4–10kHz; source levels and input states remain unmatched.

The PCM change is not uniformly tiny: manual absolute PCM16 deltas have median11,95th percentile23,99th30,99.9th≈1777 and maximum6930 (0.21149FS). Difference RMS is -46.90dBFS, with brief periodic peaks visible in the matched manual plot. Their exact relation to decoded sample content/loop boundaries is not proved by this comparison. The scalar correction is supported by the separate native SSE golden tests, not by fitting these peaks to the MP3.

Total pre-saturation clipped channel samples change9080→9116 /5,136,000 (0.1775%); invalid commands/rejected grains remain0. This host mixing limit is still unresolved. A low change in overall RMS does not demonstrate click-free or exact original output; the full unmodified before/after files remain available for human playback.

Full-file MP3 inspection and all plots remain signal measurements rather than subjective listening. The interface rejects audio input, so no claim of hearing the file is made. Neither this decoder correction nor the coarse broadband similarity establishes original BMW audio parity, authenticates a source configuration, or identifies a missing whine/pitch multiplier. Stage2 shift-state changes are outside this stage's isolated captures.
