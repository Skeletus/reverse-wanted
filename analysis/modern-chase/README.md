# Modern Chase Camera

See the [high-speed update](high-speed/README.md) and [60 fps before-and-after video](high-speed/comparison.mp4) for the current implementation. The [second comparison](refined/README.md) covers the Heat reference footage. The measurements and tuning notes below document the first version.

[Watch the comparison](modern-chase.mp4) · [Camera implementation](../../crates/rockport-runtime/src/modern_chase.rs) · [Gameplay replay](../../crates/rockport-runtime/examples/modern_chase.rs)

Press **C** during standalone gameplay to toggle between Modern Chase and the current Most Wanted 2005 view. Close remains the default. Starting with `--chase-camera far` retains Far when returning from Modern. The editor has a **Modern Chase Camera** checkbox while playing. J, K and L retain look-around behavior.

```powershell
cargo run --offline -p nfsmw-drive -- --rockport --chase-camera modern
```

## Reading the comparison

Both panels show the full 640 × 360 frame. The left panel uses the supplied Heat footage. The right panel uses GPU captures from the playable Rockport BMW, with automatic transmission and scripted driver inputs. The replay uses four ordinary 120 Hz simulation ticks per output frame and waits for streamed assets. It never assigns vehicle speed, position after spawn, or camera pose.

The 21.3-second silent edit aligns the launch and the onset of braking. The reference jumps ahead at 7.1 seconds. The final 3.3 seconds pair Heat's turning maneuver with a separate Rockport handbrake run. Each side displays its own source time. The source runs at 29.97 fps and the comparison presents one source frame per output frame at 30 fps. The roads, speed profiles, body roll and braking times differ. The lower readouts are Rockport speed, vertical FOV and horizontal eye-to-vehicle distance.

## Framing measurements

The tracker examined all 1,242 source frames. It grouped red pixels into connected components in the central lower part of the image and scored plausible lamp pairs by area, symmetry and position. The [reference measurements](reference.csv) have 1,164 paired detections. The 78 blank rows include the opening orbit and a brief occlusion around 20.9 seconds. The [rendered measurements](road-framing.csv) use the same method. Lamp angle includes vehicle roll and road camber. Lamp spacing also depends on the model, viewing angle, lighting and brake illumination. These are approximate image measurements. Footage alone cannot separate lens angle and camera distance.

| Maneuver | Heat time | Rockport time | Lamp span in pixels, Heat / Rockport | Lamp center Y in pixels, Heat / Rockport |
| --- | ---: | ---: | ---: | ---: |
| Before launch | 5.84 s | 0.90 s | 159 / 142 | 279 / 279 |
| Early pullback | 6.94 s | 2.00 s | 112 / 98 | 262 / 248 |
| Acceleration | 8.94 s | 4.00 s | 88 / 79 | 242 / 241 |
| High speed | 31.90 s | 11.90 s | 101 / 93 | 257 / 257 |
| Braking | 33.20 s | 13.20 s | 134 / 132 | 222 / 224 |
| Late braking | 34.00 s | 14.00 s | 142 / 134 | 231 / 220 |
| Recovery | 37.67 s | 17.67 s | 153 / 144 | 266 / 284 |

After the initial launch, the reference lamp spacing bottoms out near 84 pixels and then widens at sustained speed. Separate critically damped springs track speed and acceleration to reproduce that change. The first Rockport pass framed the car too small. The second pass shortened the boom and narrowed the lens. The final pass adjusted the pitch under load and slowed the braking transition. The launch reduces lamp spacing by about 44% in both clips over the first three seconds. Rockport still frames the rear lamps closer together and finishes braking sooner.

Heading follows a blend of chassis direction and travel direction during a slide. Cornering adds up to 0.58 m of lateral movement and 2.6° of camera roll. Vibration fades in above 144 km/h and stays within 9 mm per axis. The rig retracts immediately at an obstruction and eases back out. The original camera retains its own framing and projection.

## Gameplay checks

- The [road run](road.csv) reached 268.55 km/h and spent 53 rendered frames above 250 km/h. Braking started at 12.00 s. The car stopped at 14.77 s and the FOV returned within 0.1° of rest at 15.67 s. No collision or boundary flag appeared in the sampled frames.
- The vertical FOV ranged from 38.5° to 52.2°. Its largest change between adjacent 30 fps road frames was 0.482°. The 570 samples matched a classic-camera replay for all logged columns except camera measurements.
- In an early trial, holding full steering for 0.68 s led to 23.49° of sideslip and guardrail contact. The [final turn](turn.csv) starts countersteering after 0.45 s and releases the handbrake after 0.50 s. The car reached 16.04° of sideslip at 77.72 km/h, changed heading by 45° during the recovery and accelerated away without contact. Only driver inputs changed between these trials. The reference shows a turn under braking. Its exact steering and handbrake inputs are unknown.
- Some roadside surfaces in the Rockport renders appear white. Camera work left scenery and vehicle dynamics unchanged.

## Reproduce

With `NFS_MW_ROOT` set to the installed game, use new output directories. Omit `--capture` for telemetry only. GPU output includes PNGs and renderer diagnostics.

```powershell
cargo run --offline -p rockport-runtime --example modern_chase -- target/modern-road road --capture
cargo run --offline -p rockport-runtime --example modern_chase -- target/modern-turn turn --capture
cargo run --offline -p rockport-runtime --example modern_chase -- target/classic-road classic
cargo test --offline -p rockport-runtime --lib modern_chase -- --include-ignored
cargo test --offline -p rockport-runtime --lib camera -- --include-ignored
```
