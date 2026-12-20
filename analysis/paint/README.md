# Automotive paint and reflections

These images compare the polished BMW immediately before this change with the revised shared vehicle material. Each PNG is a direct 1280 × 720 engine capture. Open a thumbnail to inspect the full image. Daylight is 15:30, sunset is 17:36 and night is 23:00. The Highlands tunnel uses daylight outside.

| View | Before | After |
| --- | --- | --- |
| Daylight | ![Daylight before](before/day/street-front.png) | ![Daylight after](after/day/street-front.png) |
| Hood and roof | ![Hood and roof before](before/day/street-hood.png) | ![Hood and roof after](after/day/street-hood.png) |
| Fender | ![Fender before](before/day/street-wheel.png) | ![Fender after](after/day/street-wheel.png) |
| Rear quarter | ![Rear quarter before](before/day/street-rear.png) | ![Rear quarter after](after/day/street-rear.png) |
| Sunset | ![Sunset before](before/sunset/street-front.png) | ![Sunset after](after/sunset/street-front.png) |
| Sunset from above | ![Sunset from above before](before/sunset/street-detail.png) | ![Sunset from above after](after/sunset/street-detail.png) |
| Night | ![Night before](before/night/street-front.png) | ![Night after](after/night/street-front.png) |
| Night rear quarter | ![Night rear quarter before](before/night/street-rear.png) | ![Night rear quarter after](after/night/street-rear.png) |
| Highlands tunnel | ![Highlands tunnel before](before/highlands/street-front.png) | ![Highlands tunnel after](after/highlands/street-front.png) |
| Tunnel exit | ![Tunnel exit before](before/highlands/street.png) | ![Tunnel exit after](after/highlands/street.png) |

## Audit

I checked the shader text embedded in the saved pre-polish and post-polish graphics examples and compared the [older material captures](../materials/README.md) with the [polish captures](../bmw-polish/README.md). Both shader versions used the same pigment scaling, Fresnel term and gloss multiplier. Changes to atlas filtering, edge smoothing and the probe origin can change the appearance of highlights. The evidence does not isolate one polish change as the cause. The earlier flat areas were already visible.

At base roughness 0.36, the previous squared gloss multiplier retained only 41% of the base environment contribution. Four displaced taps from the sharp cubemap blurred edges inconsistently. A constant hemispheric term brightened paint even under a roof. Clouds appeared in the visible sky and were missing in the reflection. Screen-space hits mixed over all lighting and pigment.

The asset loader composites RGB with a grayscale coverage mask and emits opaque alpha. The texture is sampled through sRGB views, with linear-light mip filtering. Neither alpha nor the coverage mask encodes roughness. Body normals already include inverse width scaling and inverse-transpose transformation. Normal smoothing preserves panel boundaries. I retained those transforms, the 4K atlas, suspension and steering, lamp logic, camera-relative geometry and vehicle-centered probe.

## Renderer changes

- [Shared vehicle shader](../../crates/nfsmw-render/src/shader.wgsl) uses a pigmented metallic base under a dielectric coat. Linear chroma estimates the paint mixture because the original asset lacks measured material maps. Neutral and saturated endpoints use flake weights 0.61 and 0.32, with perceptual roughness 0.40 and 0.31. Clear-coat roughness starts at 0.12 with normal variance filtering and 4% normal-incidence Fresnel. Direct lights use the layered GGX response. Indirect light uses an analytic split-sum fit and attenuates the base through the coat.
- [Local HDR probe](../../crates/nfsmw-render/src/probe.rs) retains the body anchor and rolls one face per frame on Balanced, two on High. Seven new filtered levels per face cost approximately 1 MiB of texture storage. Only the faces updated this frame regenerate their levels. The [lighting functions](../../crates/nfsmw-render/src/lighting.wgsl) reconstruct uncovered sky from the same cloud field used by the viewport. The rougher base receives a wider reflection and a broad sample along the normal contributes to indirect light.
- [Screen-space resolve](../../crates/nfsmw-render/src/resolve.wgsl) replaces part of the clear-coat radiance at valid hits by adding the difference between hit color and the environment estimate. Offscreen rays retain the probe. The existing signed floating-point normal buffer carries the coat weight without another render target.

These are real-time approximations. The 256² faces use a box-filtered pyramid, without full GGX convolution or per-object parallax correction. Probes capture opaque static surroundings and approximate their lighting. Fast motion can reveal the rolling update. SSR is limited to visible geometry. Low quality omits both capture and SSR. The original vehicle geometry, material data and scene detail limit the match to Heat. A bright gap along the tunnel wall is present in both builds.

## Verification and cost

All 24 paired views matched on camera, projection, vehicle state and draw counts. Each folder contains a views.txt manifest. The vent patch stayed dark at all 729 sampled pixels through the 12-step daylight orbit. The first and last hood PNGs had the same SHA-256 digest, `91F87B674861F9906C9039F6C5DA34776D6C62811CBC5A74AE0B16A009177F1E`. The Highlands site had valid ground. An additional Highway 4 spawn failed the ground query and was excluded.

RTX 5060 Laptop GPU, Vulkan driver 621.47, Balanced preset, development build. GPU timestamp queries cover a stationary offscreen chase view with HUD for six seconds after residency and 40 warmup frames. Wall time includes CPU work and synchronization. These measurements exclude presentation, initial streaming and screenshot writes. NVIDIA-SMI usage and peak memory are device-wide.

| Condition | Frames before / after | GPU median ms | GPU p95 ms | Wall median ms | GPU load % | Peak MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Day | 872 / 1038 | 0.817 / 0.870 | 0.832 / 0.883 | 6.705 / 5.676 | 14.4 / 17.8 | 637 / 637 |
| Sunset | 821 / 1021 | 0.999 / 1.052 | 1.027 / 1.071 | 7.027 / 5.566 | 16.0 / 21.6 | 637 / 637 |
| Night | 1597 / 824 | 0.721 / 0.778 | 0.737 / 2.591 | 3.594 / 6.956 | 21.2 / 19.3 | 637 / 637 |
| Highlands | 610 / 984 | 0.737 / 0.781 | 3.827 / 0.801 | 9.687 / 5.422 | 12.6 / 16.7 | 605 / 605 |

The initial median GPU cost increased by 0.044–0.057 ms. Frame-time tails varied substantially in both directions. Wall-time variation is too large to infer a gameplay FPS change.

### Repeat measurements

| Run | GPU median ms before / after | GPU p95 ms before / after |
| --- | ---: | ---: |
| Night repeat, after build first | 0.711 / 2.567 | 2.517 / 2.656 |
| Highlands repeat, after build first | 0.741 / 3.877 | 3.871 / 3.946 |
| Night with clock sampling on both runs | 0.711 / 0.773 | 2.476 / 2.443 |

The Highlands repeat recorded 810 MHz memory for 2 of 7 samples before and 6 of 7 after. The last night comparison recorded 9,001 MHz for 19 of 21 samples before and 18 of 21 after. Both had two samples at 810 MHz. The comparable night run added 0.062 ms at the median. No clocks were locked. Frame outliers and device power state changes make the application-level cost uncertain. Timing and clock logs use repeat- and paired- prefixes in the relevant image folders. Clock columns are timestamp, graphics MHz, memory MHz, performance state, utilization percent and, for paired runs, memory used in MiB.

### Regression checks and reproduction

147 enabled renderer and runtime library tests and two installed-asset wheel and camera tests passed. The rebuilt drive executable completed all seven no-audio checkpoints. The editor passed Play cancellation, Play, Pause, 100 exact steps, Resume and Stop with its document unchanged.

Run from the repository root with NFS_MW_ROOT set. The [capture script](../../tools/paint-comparison.ps1) expects fresh output directories. The optional baseline directory should contain all four original graphics example runs, including camera and vehicle metadata. The local baseline executable in target is a build artifact.

```powershell
cargo build --offline -p rockport-runtime --example graphics
./tools/paint-comparison.ps1 target/paint-recheck -Baseline target/paint-before
```

