# G10.2 · Rockport terrain and rock formations

[Drag to compare five views](index.html) · [Car at the reference cliff](reference-car.png) · [Frame data](benchmarks.csv) · [All 605 sectors](sectors.csv)

At North Junction, the new ribs rise above the old ridge line, overlap one another and cast shadows down the rock face. Look along the fence to see where the geometry tapers back toward the original ground. The gallery uses unedited 1280 × 720 captures from the Rust renderer. The comparison camera approximates the supplied screenshot with the car outside the frame. The separate car-level view shows the same location after one second of suspension settling.

## What changed across Rockport

The [sector audit](sectors.csv) decoded all **605** spatial sectors and ran the production batching and terrain code. **422** contained recognized terrain materials, **299** gained triangles, **276** had measurable vertex displacement and **180** received instanced outcrops. These groups overlap. Flat ground, protected approaches and sectors without qualifying materials can remain unchanged.

| Terrain geometry | All sectors combined | North Junction sector 1754 |
| --- | ---: | ---: |
| Source triangles | 220,027 | 2,045 |
| Near triangles | 6,122,805 | 70,027 |
| Simplified triangles | 1,864,660 | 21,952 |
| Vertices displaced over 0.1 mm | 1,954,869 | 16,858 |
| Candidate vertices inside the protection band | 867,856 | 15,255 |
| Outcrop placements | 70,076 | 392 |

The two triangle totals are alternative levels of detail for the same 2,684 terrain batches. Both exclude the instanced library. The simplified meshes use 69.5% fewer triangles than the near meshes. Only resident sectors occupy the streaming pool. The additional terrain vertex and index data totals 242.82 MiB across the inventory, with a maximum increase of 3.71 MiB for one sector.

## Measured rendering cost

Each pair uses the same vehicle pose, camera matrix, resident sector IDs, time of day and Balanced quality. Arrows run from the pre-G10.2 renderer to the remaster. Times and memory figures are means.

| View and source images | Scene triangles | GPU ms | Frame ms | Frames/s | Dedicated GPU MiB |
| --- | ---: | ---: | ---: | ---: | ---: |
| North Junction 15:30 · [before](before/junction.png) / [after](after/junction.png) | 113,055 → 345,171 | 0.756 → 1.270 | 9.788 → 12.297 | 102.17 → 81.32 | 592.71 → 557.01 |
| Highway 4 15:00 · [before](before/tunnel.png) / [after](after/tunnel.png) | 32,141 → 307,162 | 1.363 → 2.156 | 3.968 → 6.434 | 252.02 → 155.42 | 457.01 → 492.88 |
| Highlands 15:48 · [before](before/highlands.png) / [after](after/highlands.png) | 223,914 → 620,046 | 0.516 → 1.435 | 10.015 → 12.472 | 99.85 → 80.18 | 592.77 → 560.76 |
| Golf course 13:00 · [before](before/golf.png) / [after](after/golf.png) | 85,877 → 394,631 | 0.945 → 1.690 | 5.799 → 6.852 | 172.45 → 145.95 | 521.14 → 524.95 |
| North Junction 20:30 · [before](before/night.png) / [after](after/night.png) | 113,055 → 345,171 | 0.916 → 0.933 | 8.955 → 9.824 | 111.67 → 101.80 | 581.71 → 557.01 |

**The largest mean GPU increase was 0.919 ms in the Highlands.** Mean frame latency rose in every view. At North Junction the new scene submitted 226 rock instances in 48 draws, accounting for 103,752 of the 345,171 triangles. Its 95th-percentile frame time reached 18.647 ms. The night baseline varied considerably, with a GPU median of 0.514 ms and a 95th percentile of 1.941 ms. The mean alone understates the typical night cost.

Sector preparation also took longer. Waiting for the initial streamed set to become ready increased by 0.49–1.62 s across the five pairs in the debug build. The Highlands rose from 2.72 to 4.34 s. These waits are outside the steady-state frame measurements.

### How to read the measurements

- Windows, NVIDIA GeForce RTX 5060 Laptop GPU, driver 621.47, Vulkan, Cargo dev profile. Each process warmed up for 40 frames, then rendered for six seconds at a fixed view and hour. One run per configuration. Wind and GPU clocks can vary.
- GPU timestamps bracket the renderer draw. Frame latency includes CPU encoding, queue submission and synchronous GPU completion. It excludes presentation, initial streaming, PNG output and readback. These frame rates describe the offscreen benchmark. Live driving, traffic and editor overhead can change them.
- Scene triangles count visible indexed scene draws and camera-visible rock instances, excluding repeated shadow and reflection draws, procedural ground cover and post-processing. The [capture records](checks/captures.txt) include camera matrices, residency, CPU encoding, instance counts and timings.
- [Windows process counters](checks/gpu-memory.csv) sampled dedicated and shared GPU memory 20–21 times per run during the timed interval. Dedicated usage varied from a 35.70 MiB reduction to a 35.87 MiB increase. Shared cliff textures reduce duplicated uploads. The renderer's streamed payload estimate excludes allocator overhead and fixed resources. It is a different measure from the process counters.
- The shared rock buffers and instance stream use 1.92 MiB, the mipmapped mineral map uses 1.33 MiB and the read-only CPU clearance index holds 13.87 MiB of data. CPU construction scratch space and driver allocations are additional.

## Geometry, materials and streaming

The [terrain worker](../../crates/nfsmw-render/src/terrain/mod.rs) identifies cliffs, mixed slopes, grass embankments, mountains, panoramas and existing boulders by source object and atlas. It allocates up to 52,000 additional vertices per sector by slope, area and edge length. [Conforming edge splits](../../crates/nfsmw-render/src/terrain/refine.rs) keep adjacent triangles connected. Open borders and shallow incident faces stay fixed. Tilted rock beds, crossing joints and erosion shift free vertices, followed by a normal rebuild. The near mesh morphs toward its parent over 72–110 m. The draw switches to the shorter index list once its bounds clear 112 m.

The [rock library](../../crates/nfsmw-render/src/terrain/stone.rs) generates 16 closed, fractured forms with 1,152, 288 and 72 triangles per variant. Placements follow local bedding and anchor to vertices retained at both mesh levels. [GPU instancing](../../crates/nfsmw-render/src/terrain/instances.rs) batches by variant and projected size. Separate camera and sun culling share a stream capped at 4,096 instances and 48 draws per pass. Balanced quality withdraws distant formations into the terrain by 255 m. Sector eviction removes the placements with their owner.

The [material shader](../../crates/nfsmw-render/src/terrain/rock.wgsl) blends two scales of world-space triplanar mineral detail, cavity occlusion, roughness and oxide staining. Moisture, slope, the original atlas and shelf exposure control soil, grass and moss. Ground cover samples the refined near surface. Both the displaced mesh and outcrops participate in the existing daylight shadow pass. The existing 128 m sun map, Low-quality shadow setting and unshadowed local night lamps still apply. Reflection probes see the remeshed terrain with simplified shading and omit the separate outcrop instances.

## Road clearance and verification

Collision, picking and navigation retain the source geometry. A [read-only index](../../crates/nfsmw-render/src/terrain/clearance.rs) includes original support triangles across sector boundaries and the bottom 1.5 m of static barriers. Local verge, pavement and tunnel surfaces add further exclusions. A Highway 4 test revealed a protrusion from a different sector during development. The final tunnel image includes the cross-sector correction.

- Displacement is zero inside 1.95 m of indexed surfaces, then ramps over 3.1 m. Maximum base offsets are 0.52 m on banks, 0.87 m on transitions, 1.36 m on local cliffs, 4.5 m on mountains and 24 m on distant panorama geometry. The audit validated mesh data and checked the enclosing sphere of **every** outcrop for at least 2 m of separation from indexed physical surfaces.
- At North Junction two 720-tick trials each used 120 neutral ticks and 600 low-speed control ticks. The pre-existing driving executable and rebuilt executable produced byte-identical traces, including wheel heights, material IDs, vehicle pose, speed and stream readiness. No invalid wheel queries, boundary blocks or obstacle collisions occurred. All four wheels were grounded from ticks 27 and 62 respectively. [First trial before](checks/physics-before.csv) / [after](checks/physics-after.csv) · [Second trial before](checks/contact-before.csv) / [after](checks/contact-after.csv).
- A [persistent renderer test](checks/streaming.txt) visited [six road checkpoints and three revisits](checks/streaming.tsv). All nine reached zero pending uploads. Sector 141 returned to 135,990 visible triangles on both revisits and sector 930 returned to 99,448. The checkpoints use teleports.
- All 228 enabled library tests in the four affected packages passed. Five additional installed-data tests passed. The editor and driving applications built and the all-target workspace check passed with warnings.

**Limits of verification.** The sector audit is automated. The five visual comparisons cover four locations. The clearance guard constrains displaced vertices and bounds entire outcrops. It does not prove separation for every point inside every triangle, every jump or every off-road contact. Visual relief beyond the protected driving area intentionally differs from the original collision surface. A complete continuous drive through all sectors remains unverified.

## Reproduce locally

Use PowerShell 7 from the repository root with `NFS_MW_ROOT` set to the installed data. The retained reference binary in the local build directory was captured before the terrain changes with the same camera controls. Build artifacts are local. Omit `-Reference` to measure just the current renderer.

```powershell
cargo build --offline -p rockport-runtime --example graphics
cargo build --offline -p rockport-editor -p nfsmw-drive
cargo run --offline -p rockport-assets --example terrain_inventory > target/terrain.csv
./tools/terrain-benchmark.ps1 -OutputDir target/terrain-run -Reference target/g102-reference.exe
./target/debug/nfsmw-drive.exe --map-fidelity-checkpoints analysis/g10.2/checks/physics.tsv target/terrain-physics
./target/debug/nfsmw-drive.exe --map-fidelity-checkpoints analysis/g10.2/checks/contact.tsv target/terrain-contact
./target/debug/nfsmw-drive.exe --rockport-stream-captures target/terrain-stream
cargo test --offline -p nfsmw-render -p rockport-assets -p rockport-world -p rockport-runtime --lib
cargo test --offline -p rockport-assets -p rockport-world --lib -- --ignored terrain_clearance_finds_roads highway4_tunnel_preserves highlands_tunnel_keeps original_industrial_visibility_prioritizes installed_pursuit_support_owners
cargo check --offline --workspace --all-targets
```

For the additional car view, run the following in a fresh PowerShell session and open `target/terrain-car/street.png`.

```powershell
$env:ROCKPORT_CAPTURE_SITE = 'north-junction'
$env:ROCKPORT_CAPTURE_VIEW = '2865.3 48.35 -2705.85 2870.16 48.63 -2709.33'
$env:ROCKPORT_CAPTURE_HOUR = '15.5'
./target/debug/examples/graphics.exe target/terrain-car
```
