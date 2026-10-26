# M6.1 captured telemetry analysis

Read-only analysis of the six current `scenarios/*.csv` driving traces, excluding the triangle survey. No scenarios were rerun. Calculations use Python's standard CSV/math libraries. The first 120 rows are the neutral settling interval; results below use rows 120 onward, labeled time >=1.000 s. Time labels are those recorded by the harness, not original-game timestamps. Each trace uses original sector 141 collision strips through the Rust adapter, not original-game physics telemetry.

## Post-settle summary

| Trace | Samples | Contact-count distribution | Material keys observed | Guard samples | Max absolute vertical acceleration (m/s²) |
|---|---:|---|---|---:|---:|
| stationary | 360 | 4:360 | 19db2f1e | 0 | 0 |
| accelerate | 360 | 4:360 | 19db2f1e, 35187254 | 0 | 10.973744 |
| steer | 360 | 4:360 | 19db2f1e, 35187254, 6ca26f9b, 90a4d09a | 30 | 51.804016 |
| original_uphill_candidate | 240 | 4:240 | 19db2f1e | 0 | 7.560632 |
| original_downhill_candidate | 240 | 4:57, 3:46, 2:137 | 19db2f1e, 6ca26f9b, 90a4d09a | 0 | 65.518750 |
| original_material_19db2f1e | 360 | 4:360 | 19db2f1e | 0 | 0 |

No post-settle row has zero or one grounded wheel. There **are** episodes of one wheel lost (three grounded) and two wheels lost (two grounded) in the downhill candidate. All post-settle airborne-duration values are zero; full-airborne samples in aggregate `RESULTS.txt` belong to settling, not a driven jump. Steering encounters its first guard at 3.4333334 s; its later frozen/rejected states must not be interpreted as unconstrained vehicle response.

Across all six complete traces, chassis position, quaternion, velocity and vertical acceleration contain no nonfinite values. Post-settle compression, wheel vertical velocity, tire forces and loads are finite. Every post-settle ungrounded wheel has zero longitudinal force, lateral force and normal load. Optional missing-contact coordinates may be NaN by design and were excluded from geometry differences.

## Material transitions actually observed

The traces do establish operational per-wheel material changes on original geometry, though these were incidental along scripted input routes rather than isolated transition experiments. `surface-attribute-records.json` identifies 19db2f1e as asphalt and 6ca26f9b as concrete; 90a4d09a is the native fallback. This analysis leaves 35187254 identified by collection key without guessing a semantic name.

Acceleration provides the cleanest example, with four contacts and no guards throughout:

| Transition | Wheels | Recorded time |
|---|---|---:|
| 19db2f1e → 35187254 | front 0,1 | 2.4250002 s |
| 19db2f1e → 35187254 | rear 2,3 | 2.5583334 s |
| 35187254 → 19db2f1e | front 0,1 | 3.0583334 s |
| 35187254 → 19db2f1e | rear 2,3 | 3.1500000 s |

Steering separates wheel arrival times. Wheels 0/1 enter 35187254 at 2.4250002/2.4416668 s, wheels 2/3 at 2.5583334/2.5750000 s. They return to asphalt individually between 3.1333334 and 3.266667 s, then enter concrete at 3.2833335 (w0), 3.2333336 (w1), 3.3750002 (w2), and 3.3250003 s (w3).

The downhill trace changes asphalt to concrete at 1.3166667 s on w1 and 1.9916668 s on w3. W0 goes through fallback at 1.8750001 s before concrete at 1.9500000 s; w2 goes through fallback at 2.2583334 s before concrete at 2.3166668 s.

Fallback material is **not proof of a physical fallback-material triangle**. At downhill times 2.4583335 (w0), 2.2583334 (w2), 2.6000001 (w3), and steer time 3.4166667 s (w1), telemetry reports query_valid=0, retained_valid=1, grounded=1 with key 90a4d09a. These are observable retained-plane/missing-query states, consistent with the explicit distinction between current material lookup and retained geometry.

No isolated force comparison follows from a material change alone: load, slip, steering and geometry also vary. Asphalt/concrete may share tire coefficients. The synthetic force-path surface regression isolates coefficient consumption; these traces instead exercise asset-key assignment during motion.

## Partial loss on the downhill candidate

Intervals below include the first and last recorded sample. Wheel ordinals are native, not renderer order.

| Time interval (s) | Grounded count | Missing wheels |
|---|---:|---|
| 1.3666668 | 3 | 3 |
| 1.3750001–1.9416667 | 2 | 0,3 |
| 1.9500000 | 3 | 3 |
| 2.0666668–2.4250002 | 3 | 1 |
| 2.4333334–2.9916668 | 2 | 1,2 |

Four contacts recover between the first and second groups. The final group remains unresolved at the bounded trace endpoint; do not claim subsequent recovery. These are natural results of the chosen downhill input route, not deliberately isolated one-wheel/two-wheel suspension tests. There is no fully airborne landing event after settling.

## Geometry variation and discontinuities

Computed contact-height steps are consecutive finite values of the derived vertical plane intersection, not raw triangle vertex changes. Normal differences below are Euclidean differences of recorded normals, not angles.

- Acceleration: largest per-tick height step 0.01140 m (w2, 3.9916668 s); largest normal-vector change 0.035574 (examples: w0 at 2.3833334 s, w3 at 2.4416668 s, w2 at 2.516667 s). This demonstrates changing sampled road geometry during four-wheel support.
- Uphill: largest height step 0.01355 m (w1, 2.8833334 s); largest normal change 0.019591 (w0/w3 at 2.7416668 s and w2 at 2.8833334 s).
- Steering: 0.09765 m height steps as wheels enter concrete (w0 at 3.2833335 s, w3 at 3.3250003 s, w2 at 3.3750002 s). These precede the first guard. They are evidence of sampled raised-surface transitions, **not identification or controlled validation of a particular curb**.
- Downhill: height steps 0.09332 m (w1, 1.3166667 s), 0.09238 m (w3, 1.9916668 s), and 0.09641 m (w2, 2.3166668 s), associated with material changes. Normal changes at those events are approximately 0.01747, 0.01747 and 0.01683. Both topology selection and actual geometric height changes can contribute; the traces alone cannot separate them.
- Both stationary cases have zero post-settle contact-height and normal changes.

## What this covers and what remains

These existing traces cover stationary support, four-wheel motion over changing normals/elevation, actual per-wheel material-key transitions, incidental one-/two-wheel loss with zero unloaded tire forces, and a partial-contact recovery. Thus the blanket statement in `scenarios/RESULTS.txt` that material-transition driving is not established is too strong if interpreted as no observed material transitions; **controlled transition response and original-game parity remain unestablished**.

The downhill route is not a pure smooth downhill test: it crosses material/height discontinuities and spends 183 of 240 post-settle samples with fewer than four contacts. The steering trace ends with guard interference. Neither should be presented as clean handling-fidelity evidence. Deliberate curb crossings, a controlled full jump/landing, matched original-game measurements and an explanation of the selected raised surfaces remain outstanding. No original-game parity follows from these Rust telemetry observations.
