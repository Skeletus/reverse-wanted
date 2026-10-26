Subsequent transmission/input work supersedes the automatic-shift limitation below: see [automatic-transmission-integration.md](automatic-transmission-integration.md) and [low-speed-investigation.md](low-speed-investigation.md). This document preserves the preceding pass.

# M5 manual-feedback pass

M5 remains in progress. The user compared with keyboard input and no tuning changes. Existing suspension, force-based dynamics, asset fidelity, collision guards and Rosewood boundaries are preserved.

## Performance

[Performance investigation](performance-investigation.md) records timestamped CPU phases, streaming events, physics substeps, process counters, individual stalls and reproducible commands. The demonstrated 1.35-second stall combined repeated sector admissions and collision-grid reconstruction with synchronous scene preparation and GPU resource uploads. Admissions now occur once per rendered frame, collision grids are built once per sector on the worker, composite queries preserve ordering, and bounded incremental uploads publish complete sectors atomically. CPU batching, validation, payload accounting and texture fingerprints also run on the asset worker. Collision classification is performed on original unbatched mesh names.

The fixed clock retains 120 Hz ticks, at most 12 ticks and 100 ms admitted elapsed time. Excess wall time is explicitly discarded and traced. Long delays never become a large physics timestep. GPU hardware timelines and OS wait attribution are unavailable because WPR was denied by host policy; render API timings alone do not establish GPU execution time.

## Verified handling integrations

Native crank torque now uses original per-gear efficiency samples (BMW samples are all 1), replacing the active legacy 0.85 factor. [Powertrain audit](standing-start-powertrain-audit.md) and [tire audit](standing-start-tire-audit.md) trace the dependencies. Rear wheelspin already occurs at the first coupled clutch tick, 0.066667 seconds, in both the historical and corrected scenarios. Correct efficiency does not uniformly increase initial slip. Later peaks coincide with host automatic shifts and are not standing-start evidence. Automatic shift/clutch transient policy remains unresolved.

The playable native profile now uses the recovered central steering limit/history/filter before the existing independent wheel-angle split and force pipeline. Signed forward speed, rear tire slip in turns, raw packet input and explicit native scalars feed the recovered routines. See [steering evidence](player-steering.md), [units audit](steering-units-audit.md), [keyboard context](keyboard-physics-context.md) and [bounded input investigation](keyboard-input-producer.md). No guessed speed multiplier or keyboard ramp was introduced. Physical keyboard value production, device override, original control cadence and the controller-dependent rear-grip gate remain unresolved. The recovered fallback can produce larger coasting angles than the prior host filter; reduced subjective sensitivity is not claimed.

## Validation and limits

160 workspace tests and seven installed-asset tests pass, as does strict Clippy. Fixed-delay regression, deterministic launch/steering/braking/cornering CSV scenarios, bounded map simulation and GPU capture smoke checks are recorded under this directory. Renderer preparation tests compare triangle attributes, texture pixels and payloads and reject malformed inputs. See final-prepared tests/build/Clippy logs for the final worker wiring.

Scenarios use real acceleration to attain their target speeds and report the actual speed during the steering pulse. They are Rust regressions, not measurements from the original. Original parity remains unmeasured. Partial throttle still permits a small backward creep, automatic shifts remain a host policy, and the earlier full-route obstacle-proxy failure remains unresolved; bounded smoke tests do not establish complete route coverage.

Use [manual comparison protocol](manual-comparison.md) for matched original measurements. Runtime profiling can be repeated with tools/run_m5_profile.ps1; summary scripts retain individual stall context and report dropped trace events.

Final 900-frame profile: p50 35.94 ms, p95 54.80 ms, p99 68.77 ms, maximum 108.38 ms (baseline maximum 1349.19 ms). Complete trace, zero drops.
