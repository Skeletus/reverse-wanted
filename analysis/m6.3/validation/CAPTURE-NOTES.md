# Original-world prop capture evidence

`m63_props_capture` uses the installed BMW configuration and full `Drive::step`,
the original prop registration/placement, original collision world, and renderer
instance deltas. The observer camera and starting BMW pose/speed are diagnostic.
There is no matched original-game recording or measured parity claim.

The sector 171 / 60 km/h run targets scene 131, instance 7, registration byte
offset 173227744, original cone at (976.42786, 152.34215, -2147.879).
The first impulse occurs at tick 1; maximum displacement over 360 ticks is
14.873478 m. The preserved original mass is 100; gravity is -13. The provisional
host contact solver is responsible for the trajectory.

`sector744-180` verifies the second supported type: original roadwork pylon
`XO_RWPilonA_1b_00`, scene 704, instance 16, registration offset 250900896,
at (1315.0092, 214.45793, -4382.7153). At 180 km/h its first impulse occurs
at tick 0 and maximum displacement is 18.815945 m over 360 ticks. This is
telemetry-only. Full Drive median/p95 were 0.0886/0.2928 ms; sector171's first
telemetry run was 0.1226/0.3121 ms. These are local development-build observations.

`sector171-60-run1` contains numerical telemetry without rendering.
`sector171-60-frames` contains the first nine-frame capture; inspection revealed
the observer camera was partly inside a building, obscuring the cone trajectory.
It is retained as an unsuccessful visual framing attempt, not presentation evidence.
`sector171-60-clear` is the subsequent camera correction. Visual inspection of
`before.png` and `after-012.png` confirms the target cone moves with the BMW while
the neighboring cone retains its original placement. Use that pair for review.
Later frames leave the fixed observer's view and the BMW intersects the camera
near plane; those frames are retained but are not useful presentation views.
The offscreen helper captures only the initially loaded sector; gray areas beyond
its mesh coverage are a limitation of this diagnostic, not evidence of missing
geometry in the full streaming runtime.

Timing files measure this diagnostic's full Drive simulation and full offscreen
capture, including existing vehicle/world/rendering costs. They do not isolate
incremental prop cost and were recorded in the development profile (several
runtime/asset/render crates use opt-level 2).
Warmup exclusion applies to the first 30 measured simulation ticks.

## Failed original-world fixture attempts

The public `drive::load_at` chooses the nearest sector bounding box. These
original prop anchors selected sections with no usable ground and failed before
simulation with `spawn has no ground`:

| Requested prop owner | Selected section | Result |
|---|---:|---|
| 1504 | 265 | 0 original strips/walls/body faces |
| 907 | 947 | 0 original strips/walls/body faces |
| 405 | 445 | 0 original strips/walls/body faces |

No synthetic ground or replacement placement was introduced to bypass these
failures. They limit the diagnostic coverage and are not validated districts.
The retained automated matrix covers sectors 171 and 744 at 20, 60, 120 and
180 km/h, checking an actual impulse, displacement, finite states, and restoration.
Its command is:

Final focused run: **PASS**, 1 test / 8 original-world scenarios, 0 failed,
10.92 s execution (build/queue time excluded). The test verifies both cone and
pylon motion with the original BMW driving pipeline and restores the original
prop position, zero velocity, and dormant state after each scenario.

```powershell
$env:NFS_MW_ROOT='D:/NFS MW/Need for Speed Most Wanted 2005'
cargo test -p rockport-runtime --test m63_original_props -- --ignored --nocapture
cargo run -p rockport-runtime --example m63_props_capture -- NEW_OUTPUT_DIR 171 60
```

Output must be a fresh directory outside the original installation. Add
`--telemetry-only` after the speed to skip GPU capture.
