# M6.1.5 validation method

The executable harness is `crates/nfsmw-drive/src/rockport_validation.rs`. It uses installed original assets read-only and existing vehicle, collision, rendering, and streaming APIs. It does not change physics.

```powershell
cargo run --offline -p nfsmw-drive -- --game-root 'D:\NFS MW\Need for Speed Most Wanted 2005' --rockport-validation analysis/m6.1.5/validation-current --no-audio
cargo run --offline -p nfsmw-drive -- --game-root 'D:\NFS MW\Need for Speed Most Wanted 2005' --rockport-seams analysis/m6.1.5/validation-seams --no-audio
cargo run --offline -p nfsmw-drive -- --game-root 'D:\NFS MW\Need for Speed Most Wanted 2005' --rockport-sector-capture 141 analysis/m6.1.5/validation-capture141 --no-audio
cargo run --offline -p nfsmw-drive -- --game-root 'D:\NFS MW\Need for Speed Most Wanted 2005' --rockport-stream-captures analysis/m6.1.5/validation-gpu-stream --no-audio
cargo run --offline -p nfsmw-drive -- --game-root 'D:\NFS MW\Need for Speed Most Wanted 2005' --rockport-boundary-seams analysis/m6.1.5/validation-boundary-seams --no-audio
```

The main command first decodes every registered scenery sector and records success/failure, meshes, vertices, indices, source payload bytes, and wall time. This is an all-sector renderer input audit, not a claim that every original raw package is a scenery sector.

Independently of visual decode success, each sector's original collision strips and material profiles are decoded and used to build a ground world. Only one audited world is held at a time, without unrelated render obstacle triangles. Up to128 eligible near-horizontal triangle centroids per sector are sampled deterministically. Queries use a tight ±0.05m vertical interval, so a lower surface at a bridge or elevated road cannot satisfy the sample. Counts distinguish missing contacts, nonfinite normals, height mismatches, and overlapping material-key differences. Overlapping material precedence is not reconstructed, so a different key at an overlapping triangle is reported separately and does not automatically fail the audit. These centroid probes do not establish wheel-footprint support or classify a surface as a bridge or tunnel.

Two deterministic teleport sweeps visit twelve spatially distributed original scenery bounds and return to141. The actual asynchronous worker, residency limits, eviction, and revisit logic run normally. CPU-prepared uploads are acknowledged without allocating GPU resources. The checkpoint CSV reports wall time, resident source bytes, collision triangle count, active bounds, load/unload counters, working set, and errors. GPU allocations and upload latency are not measured. Windows working set is queried externally with Get-Process. Zero indicates an unavailable sample. Errors are sticky; a failed checkpoint count is not a distinct failed-sector count.

Actual GPU captures run in fresh child processes, one original sector each, so render event loops and GPU allocations are released between sectors. Capture sectors are spatial samples restricted to sectors whose surveyed original collision candidate has road material6ca26f9b. The capture helper itself excludes triangle flag8, searches supported road centroids, preserves the original BMW, and records1440 physical ticks:120 neutral ticks then full throttle. Failures and boundary/obstacle guards remain in the trace. Static single-sector residency and centroid spawns do not establish continuous world navigation.

The separate `--rockport-stream-captures` command uses one persistent real renderer and asynchronous GPU uploads. Six supported original road poses are visited diagnostically, followed by returning to141, revisiting the last target, and returning to141 again. The renderer publishes loaded sectors through the normal GPU completion callback and records resource residency before capture. This complements the single-sector physical captures: it demonstrates actual GPU streaming and neighbor visibility at checkpoints, but teleports between those checkpoints and does not demonstrate continuous driving.

The separate seam test reads `seam-candidates.tsv`, produced from matching original collision triangle edges. It selects a former Rosewood allowlist crossing first, then spatially distributed distinct sector pairs. Centroids less than6m apart or more than2m apart vertically are excluded. Each direction starts from a supported original centroid, then runs1200 actual physics ticks,120 neutral followed by full throttle. Only the starting pose is placed diagnostically. A recorded crossing requires movement more than2m past the original shared-edge plane with at least three grounded wheels. It does not prove arrival at a named district or prove an entire road route. The full trace retains query failures, obstacle/boundary guards, and stream readiness.

Inventory labels, authored tunnel/bridge/freeway names, visual graph paths, triangle adjacency, physical crossing measurements, and GPU captures are distinct forms of evidence. None alone proves full Rockport traversability. The visual graph route can be attempted separately with the existing route validator; graph connectivity is only a route hypothesis until continuous driving succeeds.

The focused boundary command restricts candidates to sector pairs with different membership in the retired174-sector allowlist. It prioritizes961/972 and475/1645, then tries other original pairs. It recovers the actual shared edge endpoints from both collision triangles and derives the crossing plane from that edge. Both directions require supported, unobstructed initial vehicle footprints. Ordinary full-throttle pulses, brakes, and steering target3m/s; every attempt is at most10 simulated seconds. Any boundary or obstacle guard fails immediately. Success requires30consecutive ticks at least3m beyond the exact edge, at least three grounded wheels, and a ground surface from the destination sector. It stops after two distinct pairs pass in both directions or64candidate edges have been attempted. Failed spawns and trajectories are preserved. This is bounded local crossing evidence, not proof that long routes or all districts are traversable.


The retained runs used the development profile with the repository's existing per-package optimization settings. Regression reproduction:

```powershell
$env:NFS_MW_ROOT = 'D:\NFS MW\Need for Speed Most Wanted 2005'
$env:NFSMW_GAME_ROOT = $env:NFS_MW_ROOT
cargo test --offline --workspace
cargo test --offline -p nfsmw-sector-viewer full_spatial_inventory -- --ignored
cargo test --offline -p nfsmw-drive original_world_material_keys -- --ignored
cargo clippy --offline -p nfsmw-drive -p nfsmw-sector-viewer -p nfsmw-render -p nfsmw-vehicle --all-targets -- -D warnings
```

The all-sector audit and GPU streaming command currently return nonzero for the documented unsupported environment/1957 dependency; do not interpret those as passing complete-world acceptance. See README.md and GPU-RESULTS.json.
