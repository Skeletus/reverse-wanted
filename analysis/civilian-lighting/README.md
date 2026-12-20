# Rockport · Civilian vehicle lighting

[Compare 13 before and after views](index.html) · [All 40 displays](grounds.png) · [33 moving vehicles](traffic.png) · [Lens measurements](lenses.csv) · [Capture audit](captures.csv) · [Timings](benchmarks.csv)

In the [original taxi view](before/road-06-TRAFTAXI-front.png) two camera-facing particles float above the front of the car. The [same view at 54.55 km/h](after/road-06-TRAFTAXI-front.png) shows light from the reflector bowls inside the factory headlamp panels. The night comparison uses a moving taxi on another street in Rockport. It is a test of the defect in the reference image, with a different camera and location.

## What changed

- The vehicle loader clips apertures to the original body triangles. Each lamp follows the panel at bends and uses dedicated lens UVs. Each carrier adds a single opaque draw. Pooled copies share their geometry and material. The lamp pass uses the exact body transform, including pitch, roll and suspension movement. Attached trailers receive the same control state as the tractor.
- Red position lights brighten with the applied brake. Reverse follows the gear. Amber indicators blink on a 0.8 s cycle using the lane-change decision and a look ahead along the intended route for sharp turns. Damage can disable the left circuits. The controls are visual outputs and leave the driving commands unchanged.
- The renderer fades lights in at dusk. Overhead collision queries check for continued cover along the road, with an additional check for nearby tunnel fixtures. The player BMW retains its own optics, manual headlight control and local light allocation.
- The renderer projects two low beams with a rightward rise in the cutoff, a broad lower lobe and a softened 37 m range limit. Vehicle families use warm, neutral or cooler white tints. The illumination enters the surface response of the road, scenery, vehicle paint and foliage. The existing HDR bloom responds to the emissive lenses.
- A 32 × 32 grid of 6 m cells limits each pixel to overlapping dynamic lights. The uniform uses 6,160 bytes. Low, Balanced and High admit up to 8, 20 and 32 civilian lights respectively, with projection limits of 44, 68 and 86 m from the camera. Distant pairs merge beyond 14 m on Low or 32 m on other presets. Short-range spill fades out by 36 m. Emissive lenses remain visible farther away and fade out by 190 m.

## Validation

The installed-asset audit covered **40 definitions on 33 distinct carriers**, with 376 apertures and 4,703 added triangles when counting each definition once. Maximum measured separation along the vehicle axis was 2.5005 mm. A nominal 2.5 mm offset prevents depth fighting. Tractor combinations repeat the attached trailer geometry at runtime.

The markings on several cement, dump and garbage trucks and on the ramp transporter provided no separate rear lamp artwork. These models received new clusters fitted to existing hardware. The transporter lights sit on the exposed uprights to clear the ramps. See the [moving transporter](after/road-10-SEMIB-rear.png).

The [capture audit](captures.csv) compares the original and revised renderer at 237 poses. Each pair matched on the subject's body origin, speed, camera matrix and resident sector IDs. The gallery includes full-resolution, unedited PNGs. The two contact sheets are reduced previews of renderer output.

| Coverage | Matched views | Conditions |
| --- | ---: | --- |
| Traffic Testing Grounds | 120 | Front, rear and elevated beam view of every display at 22:00. Towables have no headlights. |
| Nighttime Rockport | 99 | 33 powered definitions at 35.03–54.67 km/h on 11 lane selections, including the six native semi-trailer combinations. |
| Camper | 3 | Stationary beside a live pickup on lane 6546. The camper has no installed towing combination. |
| Automatic traffic | 2 | Front and rear of a minivan spawned by the traffic population system. |
| Daylight and tunnel | 6 | The taxi at 13:00 had zero active beams outdoors and two under the Highlands roof. |
| Effect controls | 7 | Position, brake, reverse, left, right, blink dark phase and effects disabled. |

Separate installed-data tests covered automatic population streaming, parked collision fixtures, every powered civilian driving, following and braking for the BMW, preview cleanup, manual brake and reverse, and the Highlands roof transition. The tunnel test sampled a 3.913 m overhead clearance, then checked the return to daylight on open road. The four library suites passed 240 active tests. The editor and driving executable built, and the workspace check reported existing editor warnings.

## Performance

Final paired runs on the NVIDIA GeForce RTX 5060 Laptop GPU, Vulkan driver 621.47, 1280 × 720, Balanced quality and the Cargo dev profile. Each process warmed for 40 frames and measured six seconds at a fixed camera pose. GPU timestamps bracket the scene draw. Offscreen frame times include CPU encoding and synchronous GPU completion, excluding presentation, streaming, simulation and PNG readback.

| Night scene | Mean GPU ms | Mean frame ms | Visible triangles | Civilian lights in final frame |
| --- | ---: | ---: | ---: | ---: |
| City taxi | 0.751 → 0.816 | 4.136 → 4.556 | 50,374 → 50,521 | 4 |
| Highlands tunnel | 0.654 → 0.705 | 9.437 → 9.061 | 379,174 → 379,321 | 4 |
| Full display fleet | 0.568 → 0.678 | 2.412 → 2.890 | 93,001 → 96,568 | 20 |

The full display had 46 carriers including mounted trailers. The renderer selected 16 front beams and four short-range lights. GPU cost rose by 0.051–0.110 ms across the three final pairs. Frame time varied more. The [CSV](benchmarks.csv) also includes the first city and tunnel runs before the renderer combined the two mesh scans. In that earlier tunnel run, mean frame time went from 9.090 to 10.416 ms. These measurements describe the captured scenes on this machine.

## Limits

The projection uses a bounded forward lighting pass without per-headlamp shadow maps. Light can pass through occluders. The color temperatures and intensity curves are visual calibrations. Indicators infer turns from the route, so a tight bend may trigger them. The tests use live driver states and resident Rockport scenery at selected checkpoints. They do not constitute an uninterrupted drive along every route.

## Reproduce locally

Run from the workspace root in PowerShell with `NFS_MW_ROOT` pointing to the installed data. Use an empty output directory for the benchmark markers.

```powershell
cargo run --offline -p rockport-assets --example civilian_lamp_inventory > target/optics.csv
cargo build --offline -p rockport-runtime --example civilian_lighting
./target/debug/examples/civilian_lighting.exe target/lighting-replay all
cargo test --offline -p nfsmw-render -p rockport-assets -p rockport-runtime -p rockport-world --lib
cargo test --offline -p rockport-runtime --lib traffic_visual -- --include-ignored
cargo test --offline -p rockport-runtime --test traffic_grounds -- --ignored --test-threads=1 installed_automatic_traffic_streaming installed_all_powered_civilians_drive installed_catalog_and_parked_collision_lane installed_traffic_follows_and_brakes_for_bmw installed_traffic_effect_controls_and_cleanup installed_manual_civilian_lights_follow_pedal_and_gear
cargo build --offline -p rockport-editor -p nfsmw-drive
cargo check --offline --workspace --all-targets
```

Individual jobs include `grounds`, `grounds-rigs`, `road-00` through `road-10`, `ambient`, `camper`, `effects`, `day`, `tunnel`, `bench-city`, `bench-tunnel` and `bench-fleet`. The local build directory retains the original renderer with the same camera harness, the unabridged captures in `target/civilian-before` and `target/civilian-after`, and the final timing records in `target/traffic-final`.
