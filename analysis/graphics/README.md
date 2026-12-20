# Rockport renderer comparison

Captured from the Rust engine at 1280×720 using the same BMW, streamed intersection, camera and HUD. [Renderer notes and reproduction steps](../../docs/rockport-engine/GRAPHICS.md)

| Original renderer | Balanced at 15:30 |
| --- | --- |
| ![Before](before/street.png) | ![After](balanced/street.png) |
| ![Original vehicle](before/street-detail.png) | ![Paint and glass](balanced/street-detail.png) |

| Dawn at 06:15 | Sunset at 17:39 |
| --- | --- |
| ![Dawn](dawn/street.png) | ![Sunset](sunset/street.png) |

| Night at 23:00 | Headlamps and road surface |
| --- | --- |
| ![Street lighting](night/street.png) | ![Front view](night/street-detail.png) |

## Frame latency

NVIDIA GeForce RTX 5060 Laptop GPU, Vulkan, driver 621.47, Cargo dev profile. Each row links to the original synchronized measurements. GPU utilization and memory are device-wide samples from NVIDIA SMI. Each adjacent `gpu.csv` contains utilization in percent and memory used in MiB.

| Run | Frames | Mean ms | Median ms | p95 ms | Mean GPU | Peak MiB | GPU samples |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [Original](before/street-latency.txt) | 1469 | 4.083 | 4.097 | 5.445 | 11.9% | 467 | 22 |
| [Low](low/street-latency.txt) | 1401 | 4.284 | 4.099 | 6.898 | 10.8% | 519 | 22 |
| [Balanced](balanced/street-latency.txt) | 839 | 7.155 | 6.799 | 10.982 | 11.6% | 519 | 21 |
| [High](high/street-latency.txt) | 768 | 7.819 | 7.352 | 12.117 | 16.8% | 519 | 22 |
| [Balanced dawn](dawn/street-latency.txt) | 759 | 7.914 | 7.591 | 12.001 | 15.7% | 519 | 22 |
| [Balanced sunset](sunset/street-latency.txt) | 791 | 7.584 | 7.098 | 11.841 | 16.0% | 519 | 21 |
| [Balanced night](night/street-latency.txt) | 726 | 8.268 | 8.001 | 11.640 | 26.0% | 519 | 21 |

After residency and 40 warm-up frames, the harness times six seconds of draw encoding, submission and waiting for the device each frame, including the HUD. The detail view is outside the measurement. Simulation, streaming, presentation and image readback are excluded. The baseline uses the original shader with the timing harness added. Material-aware batching and culling changed visible draws from 811 to 819 and visible triangles from 121,020 to 121,008.

Balanced added 3.072 ms to the mean and 52 MiB to observed peak device memory. A single short run per configuration cannot reliably rank the presets. Clock speeds and background GPU activity were uncontrolled. These figures measure synchronized render latency at one location. They do not establish gameplay FPS, GPU-only execution time, process-specific VRAM or sustained performance across Rockport.
