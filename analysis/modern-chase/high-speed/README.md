# Modern Chase at speed

[Watch the 60 fps comparison](comparison.mp4) · [Camera](../../../crates/rockport-runtime/src/modern_chase.rs) · [Scenery blur](../../../crates/nfsmw-render/src/resolve.wgsl)

In Rockport Game, select **Settings → Driving → Chase camera → Modern**. In Free Roam, press **C** to switch between Modern and Classic. Camera shake and motion blur have independent controls in the game.

## What changed

The camera pulls back at launch. As acceleration tails off, it moves closer while continuing to widen the field of view. That keeps the car prominent and shows more of the passing roadside. The rig sets how much of the frame the rear of the car should fill and where the lamps should sit, then works out the camera position for the current lens and pitch. It leads gentle turns using the filtered heading rate and limits that lead during a slide.

Nitrous adds a short pullback only when the reservoir drains. The camera shake switch suppresses that response along with acceleration and braking jolts, banking and bounce. Scenery blur follows projected travel, softens toward the center and excludes the immediate area around the car. The HUD draws afterward.

## Comparison

The left panel shows the previous Modern camera and the right shows the update. Both use the same [scripted controls](../../../crates/rockport-runtime/examples/modern_chase.rs) in Rockport. The edit uses [road](road.csv) frames 30–989 and [turn](turn.csv) frames 165–404. The speed readout uses the sampled vehicle speed. The two lens readouts show vertical angles in degrees.

The [existing lamp tracker](../refined/measure.cjs) measured [the reference](../refined/reference.csv), [previous view](before-framing.csv) and [updated view](road-framing.csv) at 640 × 360. Each cell gives median lamp spacing and median midpoint height in pixels, measured down from the top. Time windows use the source recordings and exclude the ending timestamp.

| Phase | Heat seconds | Rockport seconds | Heat | Previous | Updated |
| --- | --- | --- | --- | --- | --- |
| Before launch | 0–0.5 | 0.5–1 | 175.1 / 260.7 | 145.5 / 271.5 | 160.5 / 256.1 |
| Pullback | 1.4–1.6 | 1.7–1.9 | 117.4 / 256.6 | 114.7 / 257.2 | 119.6 / 254.6 |
| Accelerating | 2–2.5 | 2.3–2.8 | 102.7 / 250.4 | 99.1 / 247.5 | 101.9 / 249.0 |
| Fast straight | 33.5–37.5 | 10.4–12 | 117.4 / 246.2 | 95.5 / 250.8 | 117.6 / 247.1 |
| Hard braking | 42–43 | 12.5–13.5 | 133.6 / 224.7 | 131.4 / 231.2 | 134.8 / 225.3 |

Different cars, roads, speeds, lamp shapes and lighting affect these measurements. They estimate framing and cannot establish the reference camera's exact lens, position or motion. The [countersteering run](turn-framing.csv) is a separate maneuver.

## Checks

- The road replay reached 268.552 km/h and the handbrake run reached 15.917° of sideslip. All non-camera columns matched the previous runs across 1,560 frames at CSV precision. Neither run logged a collision or boundary block. The replays use no nitrous. A unit test covers consumption, release, refill, reset and stabilization.
- The road lens ranged from 38.5° to 54.6°. The largest change between successive 60 Hz samples was 0.147°. Using the [earlier jitter measurement](../refined/README.md#high-speed-screen-movement), horizontal and vertical second differences rose from 0.38 / 0.82 px to 0.46 / 0.96 px RMS as the car grew on screen.
- At 258.4 km/h, the 1280 × 720 Vulkan benchmark on an RTX 5060 Laptop GPU measured median GPU times of 2.545, 2.592, 2.602 and 2.545 ms with blur off, on, on and off. This is one fixed view. Replay recording waits for streaming and does not measure live frame rate.

Use the [reproduction commands](../refined/README.md#reproduction) with fresh directories and add `--release --locked` to Cargo. The two focused test runs use `cargo test --release --offline --locked -p rockport-runtime --lib modern_chase -- --include-ignored` and the same command with the filter `camera`.
