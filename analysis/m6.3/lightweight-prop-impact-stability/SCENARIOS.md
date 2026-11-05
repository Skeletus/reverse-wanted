# Scenario evidence and reproduction

These are reconstruction measurements, not synchronized original-game recordings. The final supported cone/pylon policy is loaded from the original `vehicle_unaffected` field; [native findings](native/FINDINGS.md) document the derived BMW contact wrapper and fixed-vehicle packet behavior. This is distinct from globally disabling vehicle collisions or clamping yaw.

## Frozen baseline and intermediate findings

`dynamic_props.before.rs` preserves the exact pre-fix kernel (SHA256 `4f8b84d1184a96cc23e7cad9177d75b85e332adb49a9c174d256e94a8b9abf62`). `before-kernel-fixture.rs` relocates imports, copies the crate-private primitive validity predicate unchanged, omits unit tests and adds read-only telemetry. It does not change solver equations, ordering or contacts. Only diagnostic examples include this replay kernel.

The full-BMW baseline replays that old kernel on a clone after the unchanged vehicle/static step, restores the resulting velocity/angular velocity, and publishes speed using the original native-orientation dot product. Every native-body bit is asserted equal between the clone and live writeback. `baseline_writeback_exact: true` identifies these outputs. Earlier horizontal-speed writeback attempts are retained as `*-approximate-writeback.*` and are superseded.

The collision-inertia-only correction was an intermediate finding, not the final supported-prop response. Its outputs remain under `*-tensor-only*`. The original source flag and derived BMW wrapper require the supported cones/pylons to leave BMW motion unaffected while receiving impulses from its actual contact-point velocity. Two-way controls still use the recovered collision-only inertia factors.

## Controlled coupling matrix

`m63_prop_stability` runs 120 cases per version: two installed prop archetypes x five speeds (60/120/180/220/250 km/h) x three lateral prop offsets (-1.1/0/+1.1 m) x four configurations:

- One supported prop, using its native unaffected-vehicle policy after the fix.
- Five supported props in a row, using the same native policy.
- An explicit generic two-way control at the original prop mass/inertia.
- An explicit generic two-way control with both prop mass and inertia multiplied by 10.

The last two configurations are mathematical controls, not new supported original assets or heavier cone configurations. They verify that ordinary two-way feedback remains present and increases with mass under matched geometry/policy. The frozen baseline intentionally reproduces the old two-way behavior for every case, regardless of the newly decoded source flag.

The fixture uses exact installed BMW mass, driving inertia, COM and compound collision shapes, plus installed cone/pylon dimensions and inertial parameters. It runs at 120 Hz for two seconds in a bounded empty world with zero gravity, isolating contact coupling. Coasting pitch/roll can invert a projected heading axis, so first-pair angular changes and peak world-Y angular velocity are its primary measures; road-driving heading is evaluated separately.

Each event records point, normal, relative contact velocity, scalar impulse, actual linear impulse applied to each body, angular changes, velocities, contact count and solver iteration count. Dynamic-pair friction is zero in the existing host adapter. For unaffected-vehicle contacts, the scalar impulse and prop impulse remain nonzero but the actual BMW impulse is zero; a hypothetical opposite reaction is not mislabeled as applied feedback.

| Controlled measurement | Before | Final |
|---|---:|---:|
| Maximum single-supported-prop peak yaw rate | 0.335666 rad/s | 0 |
| Maximum five-in-row peak yaw rate | 0.499448 rad/s | 0 |
| Actual BMW linear/angular impulse from supported props | Nonzero | Zero, as native classification requires |
| First prop launch speed, final/before | -- | 1.057058 to 1.083626 |
| First prop angular change, final/before | -- | 1.057058 to 1.083639 |

Launch and spin increase by approximately 5.7% to 8.4% because the recovered fixed-vehicle contact denominator no longer spends impulse changing BMW motion. There is no added velocity multiplier. Original physical masses and integration inertias remain identical. Generic two-way controls retain equal/opposite linear impulses, nonzero angular feedback and stronger feedback for their heavier counterpart.

The original 90 baseline case values match `before-controlled-initial.json` exactly; 30 matched-policy controls were added. The final 120-case after run repeats byte-for-byte (`after-controlled-repeat.json`, SHA256 `3d8ee6dd75366af627ede3560793c421a5b5f17df709d5502d7f9b5022766061`). Full events are in `before-controlled.json` / `after-controlled.json`; compact results are in `controlled-comparison.csv`.

## Full-BMW original-world counterfactuals

`m63_prop_world_stability` uses original placements in sectors 171 (cone) and 744 (pylon). There are 120 runs: two sources x five speeds x three lateral vehicle offsets (-0.6/0/+0.6 m) x frozen-before/final-after/no-props/far-away-prop. Each run resets and settles the full BMW before applying diagnostic initial speed, then uses neutral input for 240 ticks. Original prop placement is unchanged in this mode.

All 30 before/after pairs generated actual prop contacts and remained finite. The final actual-impact runs match the no-props runs at **every native-body, public State and Telemetry bit over 7,200 paired ticks**. The far-away-prop runs independently match no-props for another 7,200 paired ticks. These comparisons include public speed, engine RPM, gear and wheel-rotation state, not just chassis angular velocity.

Of the 30 counterfactual pairs, 28 encountered static geometry. Their identical final/no-props traces also protect M6.2 response from the supported-prop interaction. Every nonzero static contact records point, normal, normal/friction/angular impulse, iterations and original resource ownership.

These roadside locations are not clean high-speed roads. Walls/curbs cause substantial heading changes even without props. Final headings are not uniformly smaller than the old coupled solver because the car now follows exactly its no-props path and may strike different static geometry. The evidence is that the prop adds no BMW disturbance, not that a car cannot spin after hitting a real wall. See `original-world-comparison.json` and `world-comparison.csv`.

## Full-BMW planar-road counterfactuals

The `--flat` option retains installed BMW and prop parameters but substitutes an explicitly synthetic planar road and diagnostic placement. The same two triangles are registered both for tire support and body/static contact. `flat-fixture-validation.json` records this configuration and the data hash.

The first attempt registered tire support only, causing props to fall through the plane because their world-contact query uses the separate static representation. Those failed outputs are retained as `flat-road-tyre-support-only.*`; they are not accepted road-interaction evidence.

The final corrected matrix contains 120 runs. All 60 before/after runs hit their props, with zero BMW body/static contacts. All final-impact BMW traces match their no-props counterparts exactly across 7,200 paired ticks, plus another 7,200 far-prop/no-prop paired ticks. Together with the original-world suite, this is **14,400 actual-impact/no-prop paired ticks and 14,400 additional far-prop/no-prop paired ticks**.

Across centered and off-center cases at all five speeds, the worst absolute two-second BMW heading change falls from **79.89291 degrees to 0.00003967719 degrees**. That tiny residual is exactly the no-props baseline, not a prop impulse. Final peak yaw rate is at most 0.000001165703 rad/s, again equal to no-props. Props still move and rotate; their two-second displacement ranges from approximately 24 to 132 m depending on speed/offset. These trajectories remain provisional host behavior rather than verified original-game distances.

Full results: `flat-road-comparison.json`, `flat-road-comparison.csv`.

## Mirrored geometry

Exactly mirrored mathematical fixtures are covered by kernel tests. Original BMW child geometry is not exactly symmetric: `analysis/m6.2/native/bmw-shape-records.json` gives sphere children 3/5 at `[747,-440,2105]` and `[-759,-440,2107]` mm, equal radius 0.3285973668; children 6/7 share the X/Z mismatch. The front box also has a -4 mm X offset. Equal-and-opposite offsets therefore need not produce exactly reflected prop contact normals or trajectories. Original geometry is retained. The final supported-prop BMW response is nevertheless zero on both sides, while genuine two-way controls preserve geometry-dependent differences.

## Reproduction and assertions

Use fresh output paths outside the original installation; existing outputs are refused.

```powershell
$env:NFS_MW_ROOT='D:/NFS MW/Need for Speed Most Wanted 2005'
cargo run -p rockport-runtime --example m63_prop_stability -- analysis/m6.3/lightweight-prop-impact-stability/NEW_BEFORE.json
cargo run -p rockport-runtime --example m63_prop_stability -- analysis/m6.3/lightweight-prop-impact-stability/NEW_AFTER.json --after
cargo run -p rockport-runtime --example m63_prop_world_stability -- analysis/m6.3/lightweight-prop-impact-stability/NEW_WORLD.json
cargo run -p rockport-runtime --example m63_prop_world_stability -- analysis/m6.3/lightweight-prop-impact-stability/NEW_FLAT.json --flat
python tools/m63_prop_stability_report.py
```

The report script reads the retained named outputs in this directory, writes comparison CSVs and `scenario-summary.json`, and asserts classification, actual impulse behavior, preserved launch/spin, unchanged physical mass/inertia, baseline replay consistency, two-way controls, repeat determinism and counterfactual bit matches. `VALIDATION.md` separately records workspace/build/installed tests. Interactive manual driving and synchronized original-game trajectory comparisons remain unperformed; numerical consistency must not be described as complete original-game parity.
