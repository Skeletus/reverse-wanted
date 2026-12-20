# Automotive finishes and dry pavement

Each pair uses the same streamed intersection, BMW pose, camera, HUD, time and Balanced settings. The baseline is the PBR renderer immediately before this refinement. The camera records, projection matrices and draw statistics match across both builds. The chase camera sees 819 meshes and 121,008 triangles. All PNGs are direct 1280×720 captures.

| Before | After |
| --- | --- |
| ![Original PBR vehicle](before/street-detail.png) | ![Revised silver, blue, glass and wheels](after/street-detail.png) |
| ![Afternoon](before/street.png) | ![Afternoon](after/street.png) |
| ![Low sun on pavement](before-sunset/street.png) | ![Dry pavement and roof highlight](after-sunset/street.png) |
| ![Night](before-night/street-detail.png) | ![Local light response](after-night/street-detail.png) |

[Sunset side view before](before-sunset/street-detail.png) · [After](after-sunset/street-detail.png) · [Night driving view before](before-night/street.png) · [After](after-night/street.png)

## Material audit

- **Assignment.** The broad body and hood matches captured chrome, aluminum and carbon. Plastic shared the rubber finish. Window masks, lamp lenses and opaque window panes were being shaded as one glass type. The finish on the individual draw now takes priority. Panes blend over the modeled interior with angle-dependent transmission. The existing carbon texture supplies the weave.
- **Color and texture data.** The base texture view already decodes sRGB into linear RGB. Vertex colors and tint are linear multipliers. The original vinyl compositor uses a grayscale coverage mask and an opaque final alpha. The renderer keeps those bytes intact. It estimates the pigment and flake contribution from linear chroma because the source lacks measured metal and roughness maps. Detail data uses linear UNORM with slopes in RG, fractures in B and aggregate in A. Bloom, grading, sharpening and exposure were left alone.
- **Lighting.** The previous clear coat added a second highlight without reducing the underlying response. Local lamps used a separate power highlight. Both now use a layered GGX response with Fresnel transmission. The rolling probe supplies a sharp coat reflection and a wider set of samples for the metallic base. The renderer attenuates high-frequency highlights using normal variation and weights screen reflections by the specular contribution.
- **Dry surfaces.** Bright texels used to lower roughness and the environment included another sharp sun highlight. Asphalt starts at roughness 0.91 and zero metal. Grain and paint vary roughness within 0.69–0.99. Paving uses a dielectric F0 of 0.035, three scales of filtered detail and a separate water film set to zero. Tire shadows follow transformed tread bounds. The pavement and contact changes never modify collision data.

## GPU measurements

NVIDIA RTX 5060 Laptop GPU, Vulkan driver 621.47, Cargo dev build. All times in milliseconds. Links open each run's timestamp results.

| Balanced | Frames | GPU mean | GPU median | GPU p95 | Frame mean | Frame p95 | GPU load | Peak MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [15:30 before](before/street-gpu.txt) | 1361 | 0.725 | 0.725 | 0.735 | 4.408 | 6.434 | 16.5% | 519 |
| [15:30 after](after/street-gpu.txt) | 1299 | 0.845 | 0.783 | 0.796 | 4.621 | 6.083 | 18.8% | 519 |
| [17:39 before](before-sunset/street-gpu.txt) | 1093 | 0.997 | 0.939 | 0.968 | 5.491 | 7.633 | 20.5% | 519 |
| [17:39 after](after-sunset/street-gpu.txt) | 1186 | 0.951 | 0.948 | 0.970 | 5.061 | 6.858 | 19.7% | 519 |
| [23:00 before](before-night/street-gpu.txt) | 1434 | 0.865 | 0.699 | 2.022 | 4.183 | 5.838 | 22.2% | 519 |
| [23:00 after](after-night/street-gpu.txt) | 1387 | 0.746 | 0.699 | 0.718 | 4.327 | 5.775 | 18.6% | 519 |

After 40 warm-up draws, each run measures six seconds from the chase camera. GPU queries bracket the scene, resolve and HUD. Synchronized frame times include CPU encoding, submission and a device wait. Readback, simulation, streaming and presentation are excluded. NVIDIA SMI samples are device-wide. A few long frames skewed some means and clocks were uncontrolled. Median GPU cost rose by 0.058 ms in daylight and 0.009 ms at sunset, and was unchanged at night. These single-location results cannot establish sustained gameplay performance.

[Reproduction steps](../../docs/rockport-engine/GRAPHICS.md). Use hours 15.5, 17.65 and 23. The source meshes, texture resolution, name-based material assignments, approximate probe filtering and screen-space visibility still limit fidelity.
