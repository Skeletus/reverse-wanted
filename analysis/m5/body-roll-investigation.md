# M5 chassis roll investigation (2026-10-14)

This pass preserves suspension, tire forces, inertial parameters, native automatic shifts, and idle braking. No visual lean or roll multiplier has been added. Measurements below are from the reconstruction, not the original game.

## Original data flow checked

The retained bounded Ghidra exports are SHA-bound to speed.exe `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. Reused authoritative assembly rather than decompiling the same functions again:

- `ghidra-components/0x6b1dd0.txt`: original suspension update dispatch.
- `ghidra-wheel-corrected/0x6aa020.txt`: preceding wheel compression differences generate paired anti-roll forces (6aa1ee..6aa232), progressive springs and asymmetric nonlinear dampers (6aa615..6aa745), then each wheel force acts at its compression-adjusted application point (6aabd0..6aac73). Its arm is relative to the transformed center of mass. The accumulated moment retains roll and pitch; 6aad9a..6aae07 scales only the component along body up (yaw).
- `ghidra-body-com-update/0x68d800.txt`: dynamic COM height reads chassis layout+0x50 (inches) and converts it to meters, minus ride offset and collision half-height. Fore/aft location comes from wheelbase/front axle and front bias. Zero-contact case uses 50% bias. Active owner bias and ride-height additions are zero adapters; native upgrade/tuning overrides remain unresolved.
- `ghidra-rigidbody/0x6978f0.txt`: accumulated moment feeds world inverse inertia, angular velocity and quaternion integration. This is active, not a visual suspension tilt.
- `bmw-rigidbody-parameters.json`: original GLOBALB collision half-extents [0.938,0.621,2.284]m, BMW mass 1300kg, inertia scales [1,2,1], resulting native diagonal [2427.6624,5283.6343,548.3769]kg*m^2. Roll about native forward Z uses the third component.

The active race BMW asset name is `bmwm3gtre46`, hash `0x4e085fb3`, selected by `powertrain::layout`; native-confirmed lowercase hash and `native-attribute-records.json` distinguish it from `bmwm3gtr`. Its active chassis values are progressive front/rear 7.5/7.5; spring 650/600, compression damp 60/50, rebound 75/77, anti-roll 200/200 (all multiply original 175.1268005 for force units); travel 8 inches, ride 6 inches; digression velocity 20 inches/s and exponent 0.8. COM height attribute is 9 inches (0.2286m), front bias 54%, front axle Z 1.43m, rear Z -1.3000001m. Dynamic local COM therefore is [0,-0.54480005,0.17420006] with four contacts and no owner override. Profile identity/parameters are preserved. The other `bmwm3gtr` chassis has springs 400/400 and anti-roll 275/200; changing to it without identifying the original player's actual variant would be unsupported tuning. See `suspension-kernel.md` and generated scenario `profile.txt` for complete runtime config.

## Renderer and camera audit

`native_playable::render_pose` converts the native quaternion to visual basis by multiplying Y(pi). It extracts Euler YXZ, and `Drive::frame` reconstructs Y(yaw)*X(pitch)*Z(roll), the same order. `render_body_translation` rotates the asset pivot offset by the full native orientation. Body meshes receive the full body matrix; wheel meshes receive that matrix plus independent steering/spin/compression. No render-only body flattening was found.

The chase camera follows heading, translates with the car and uses world Y; it does not follow chassis roll. Therefore camera roll does not cancel the body roll mathematically. Chase distance/target are still prior visual fits, not recovered original camera parameters. Exact visible magnitude requires matched original and reconstruction frames with the same view, maneuver and speed; this audit does not establish that the views are perceptually equivalent.

## Reproduction

```
cargo run -p nfsmw-drive --offline -- --game-root "D:\NFS MW\Need for Speed Most Wanted 2005" --roll-scenarios analysis/m5/body-roll-scenarios
python tools/summarize_m5_roll.py analysis/m5/body-roll-scenarios --output analysis/m5/body-roll-scenarios/summary.json
```

Twelve scenarios warm up through actual throttle to 10/60/160 km/h, then hold a digital left or right command for 0.5s and release for 3.5s. Both no-throttle and full-throttle W+A/D variants are recorded; the former uses actual native idle braking at low speed. All use the shared playable recovered input adapter. The synthetic flat diagnostic course does not extend playable geography. CSV records actual speed (the car coasts), finite-difference lateral acceleration, roll/pitch/yaw and world angular velocity, native quaternion versus rendered orientation error, actual applied throttle/brake, all four suspension compression/load/lateral forces/contact normals, contact count and collision/boundary guards. The read-only diagnostics do not advance state or alter physics.

## Remaining limitations

Original matched roll traces, original chase-camera parameters, any additional original render-model pose processing, suspension owner/tuning modifiers and original spatial/material lookup are unresolved. This bounded pass verifies the recovered force/integration path and the reconstruction renderer; it does not prove absence of another native visual pose consumer. The original scalar/contact/integration algorithms and current asset profile alone cannot justify increasing roll by feel. If physical roll and rendering transfer are confirmed by the scenarios, leave them unchanged until original-game matched evidence identifies a discrepancy.


## Measured reconstruction results

The initial six coast traces establish physical roll and load transfer already exist. Right turns produce positive visual roll (body up leans left); left turns produce negative visual roll (body up leans right). Peak magnitude was approximately 0.149 degrees at the low start, 0.419 at medium and 1.079 at high. Full-throttle turn-window peaks were approximately 0.319, 0.718 and 1.029 degrees. Low-speed powered release rebounds past neutral; its largest full-trace excursion is opposite the turn-direction peak. Treating a full-trace signed maximum as the turning direction would therefore be incorrect.

All twelve traces retained four active contacts, no collision/boundary interventions, and quaternion equivalence error at most 1.19e-7 (1-absolute quaternion dot). Suspension compression stayed inside the original 8-inch travel. There is no evidence in these measurements that the renderer discards physical roll. The magnitude is small and may remain visually subtle in chase view; increasing it without original matched evidence is not supported.

Speeds are measured, not held constant: coast starts near 10.3/60.96/160.26km/h fell to 0/31.7/137.6km/h by pulse end. Powered starts rose to approximately 15.6/74.3/167.5km/h. Low-speed coast applied original idle brake 0.731..1 and is consequently a brake/corner transient, not an isolated constant-speed turn. Powered cases applied throttle1/brake0 during the turn. The finite-difference lateral acceleration maximum includes discrete force transients and should not be interpreted as steady cornering g or original parity.

See `body-roll-scenarios/summary.json` and the twelve CSVs for exact values. The original-asset regression checks outward turn-window lean in both directions, recovery, full contact retention, travel limits, safety guards and native-to-render orientation transfer; it deliberately does not assert guessed original roll magnitudes.


Validation log: `body-roll-regression.log` records the installed-asset test passing all twelve scenarios. The diagnostic runner rejects nonfinite velocity/roll, collision or geographic guard intervention instead of emitting a passing contaminated result. Regression tolerances verify broad invariants and numerical quaternion transfer, not an original roll target.


| Case | Turn peak roll (deg) | Full trace peak roll (deg) | Final roll (deg) | Turn speed range (km/h) |
|---|---:|---:|---:|---|
| high_left | -1.0461 | -1.0791 | -0.0062 | 137.62 to 160.26 |
| high_left_powered | -1.0291 | -1.0493 | -0.0003 | 160.26 to 167.54 |
| high_right | 1.0458 | 1.0789 | -0.0062 | 137.62 to 160.26 |
| high_right_powered | 1.0293 | 1.0494 | -0.0004 | 160.26 to 167.54 |
| low_left | -0.1483 | -0.1483 | 0.0156 | -0.00 to 10.32 |
| low_left_powered | -0.2665 | 0.3990 | -0.0472 | 10.30 to 14.89 |
| low_right | 0.1491 | 0.1491 | -0.0178 | -0.00 to 10.32 |
| low_right_powered | 0.3192 | -0.4632 | 0.0072 | 10.30 to 15.60 |
| medium_left | -0.4154 | -0.4154 | -0.0013 | 31.72 to 61.46 |
| medium_left_powered | -0.7178 | -0.7452 | -0.0008 | 60.96 to 74.28 |
| medium_right | 0.4191 | 0.4191 | 0.0013 | 31.93 to 61.46 |
| medium_right_powered | 0.7165 | 0.7560 | 0.0005 | 60.96 to 75.00 |

The low-speed powered left recovery retains -0.0472 degrees after native braking stops the body; it has recovered most of its turn excursion but is not numerically zero. No extra neutral-angle animation or clamp is used. Maximum compression over all cases is 0.077702m, below the original 0.2032m travel.
