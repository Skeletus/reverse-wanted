M5 vehicle audio offline diagnostics

48000 Hz stereo PCM16 WAV. Original source assets are decoded at load. Each 120 Hz playable physics tick publishes its actual audio snapshot, then the exact realtime DSP renders 400 frames. Control and graph clocks, Ginsu and the native skid graph use the playable audio path.

The 500 m diagnostic flat floor is isolated from playable geography. Warmup uses two seconds of natural settling followed by actual acceleration to the named speed. No speed, RPM or pose is injected. Warmup audio maintains DSP state but is omitted from each WAV and CSV.

Gentle acceleration uses throttle 0.25, an explicit diagnostic input. Its name describes the input, not a proven forward launch: the existing partial-throttle reverse creep and rear-wheel slip remain physics limitations. Signed speed and wheel forces are recorded without changing physics to compensate for audio.

Corners coast through left steering for 0.75 s, recovery for 0.5 s, right steering for 0.75 s and recovery for 0.5 s after target-speed warmup. The automatic case uses W for 6 s, coast for 2 s and brake for 2 s. Manual shifts request E at actual 79 and 128 km/h and Q at 6.5 s. The first-gear case holds W in manual first and measures actual RPM. Pause keeps the audio clock running while physics stops; reset invokes the playable reset hook.

Peak, clipping and adjacent-sample deltas are measured before device and WAV saturation. These diagnostics establish neither matched original fidelity nor click audibility. Original gain is preserved when clipping occurs. Idle and stationary steering must have no audible tire commands. Nonfinite samples, rejected GIN regions, invalid commands and collision or boundary contamination fail the run.

The original recording uses keyboard controls and manual Q/E. The recordings are unsynchronized; automatic shifts require a separate original automatic recording. Per-triangle surface identity, spatial effects and the documented host audio adapters remain unresolved.
