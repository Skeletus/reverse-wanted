# M4 - Rosewood free roam

Scope: **Rosewood only**, per the user's correction. M1-M3 remain accepted.
Status: **Implemented and automated checks passed; user driving acceptance
pending.** This is an independent
Rust runtime using read-only original assets. The original installation is untouched.

## Run

Open `Run Rosewood Free Roam.cmd`, or:

```powershell
$env:NFS_MW_ROOT = 'D:\NFS MW\Need for Speed Most Wanted 2005'
cargo run --offline -p nfsmw-drive -- --rosewood --game-root $env:NFS_MW_ROOT --capture-dir analysis/m4/user-captures
```

Driving controls remain W/Up, S/Down brake/reverse, A/D or Left/Right steering,
Space handbrake, R reset and F12/P capture. The accepted BMW scale and chase
camera are retained. Reset returns to the cafe spawn; nearby sectors are
requested automatically. Roads outside the Rosewood scope stop at the loaded
boundary. No police, traffic, races, progression or menus are added.

## Region and asset coverage

The checked manifest contains 174 sectors: 167 core and seven boundary sections.
See `region-findings.md`, `rosewood-region.json`, `rosewood-sectors.tsv` and
`tools/probe_m4_region.py`. College/stadium landmarks, the accepted cafe scene,
source model families and geometric continuity corroborate the Rosewood grouping.
**Exact original district boundaries remain an inference**, not a recovered native
district enum. Boundary sectors include connecting geometry; other Rockport
districts are excluded.

All 174 sections decode and assemble (`loader-final-probe.log`). Cross-sector
solid/texture references are indexed by observed original chunk spans; global
sources are cached. One unavailable high-detail pipe resolves to an authored
lower LOD. Zero model instances are omitted for missing solids. Five unresolved
prop/building texture keys use explicit white diffuse fallback while preserving
geometry: `6dc61680`, `7e2734a8`, `7e2734a9`, `8b335c76`, `8c58916b`. Reports identify
each fallback. Missing road/terrain textures still fail rather than substitute.
M2 shadow-pass/race-barrier exclusions and approximate shading remain.

The separate original-road graph contains 81,443 unique candidate triangles.
79,153 (97.19%) belong to the spawn-connected component, which includes all
129 CT-road-bearing sectors. There are 162 measured cross-sector shared-edge
connections. Other components are additional disconnected surfaces within these
same sectors. This geometric test does not prove that every triangle is reachable
by the car or that every shortcut has correct native collision. Full outputs and
a 21-sector, approximately 5,008-unit route are in `road-connectivity/`.

## Streaming and resources

`SectorLoader` owns one stream file, directory and bounded shared resource caches.
A dedicated worker decodes one requested sector at a time; the driving/rendering
thread polls results. A 450-unit load range and three-second velocity lookahead
select nearby sectors; a 650-unit keep range supplies hysteresis. Current ground
is prioritized. Residency is capped at 20 sectors and 384 MiB estimated GPU
payload; renderer safety caps are 64 sectors and 512 MiB. These limits exclude
allocation/driver overhead and are not a total-process-memory promise.

Size estimates survive eviction; stale asynchronous responses are discarded.
GPU unloads release buffers/materials before uploads. The BMW's mesh indices
remain stable through world changes. Collision grids rebuild from resident real
geometry. Camera obstruction queries use the same spatial grid. Texture pixels
are shared by Arc ownership across draws, with content-based GPU deduplication
inside each sector. Only visible streamed mesh bounds are submitted, with
opaque draws ordered near-to-far; static material batching reduces draw calls.
Cache limits and measured scene-memory reductions are retained
in `loader-arc-probe.log` (sector644 about280MB logical copies versus38MB resident).

This is an independent Rust streaming policy. Existing REA/Ghidra loader evidence
is reused; matching the original scheduler/visibility/LOD policies is not claimed.

## Reproducible validation

```powershell
cargo test --offline --workspace
cargo clippy --offline --workspace --all-targets -- -D warnings
cargo run --offline -p nfsmw-drive -- --game-root $env:NFS_MW_ROOT --validate-route analysis/m4/road-probe/road-route.tsv --capture-dir analysis/m4/route-test
cargo run --offline -p nfsmw-drive -- --rosewood --game-root $env:NFS_MW_ROOT --self-test --capture-dir analysis/m4/final-streaming
cargo run --offline -p nfsmw-sector-viewer --example rosewood_roads -- $env:NFS_MW_ROOT analysis/m4/road-connectivity
```

The automated vehicle drove **501 units through 141 -> 143 -> 146**, without
teleporting or selecting scenes, with zero collision or unsupported-ground stops.
Residency loaded29 and unloaded9 sectors; the end held20 sectors and343,875,780
estimated GPU bytes. `route-test/route-check.txt` preserves per-second evidence.
The test may wait for in-flight disk work because headless simulation can outrun
real time; it does not establish hitch-free rendering at every speed.

Unit checks cover stale response rejection, ground preservation under memory
pressure, prevention of stationary load/evict loops, GPU budgets, texture sharing,
curb crossing, walls, camera clipping and previous asset/vehicle behavior. Renderer
lifecycle smoke captures load, replacement, unload-to-zero, reload and reset with
stable initial mesh indices (`renderer-streaming-smoke/`).

User driving acceptance of this Rosewood build remains pending. Automated checks
cannot certify every accessible route, native collision, or exact game behavior.

## Final GPU validation

`final-streaming/` contains all seven completed driving captures and resource
records on the AMD Vega8 Vulkan adapter. Final reset held20 streamed sectors,
326,516,456 conservatively estimated GPU payload bytes, and617 visible draws out
of2,183 resident meshes including the BMW. That frame recorded45.060ms CPU render
wall time, including surface wait/submission. These are sampled timings, not a
whole-region frame-rate guarantee; remaining performance variation is a limitation.
The scene was visually inspected with adjoining roads/buildings present.

Final workspace unit tests and all-target Clippy passed. The default launch remains
sector141; the dedicated Rosewood launcher enables automatic streaming. The original
installation remains read-only, and none of its executable code is used at runtime.
