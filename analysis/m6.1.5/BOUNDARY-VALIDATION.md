# Original boundary crossing validation

Two original sector connections pass in both directions across the retired Rosewood geographic allowlist: **961 ↔ 972** and **475 ↔ 1645**. Sectors972 and1645 were included in that allowlist;961 and475 were excluded. These are measured local crossings, not proof of complete district or map traversal.

The evidence is in `boundary-driving/RESULTS.txt` and its four per-tick CSV files. The test recovers shared edge endpoints from both original collision triangles, verifies a supported initial four-wheel footprint and unobstructed body, and uses ordinary steering, full-accelerator pulses, and braking to target3m/s. Each direction has one diagnostic initial placement with zero velocity, then actual120Hz physics. There is no position or velocity injection during driving. The actual bounded asynchronous streaming worker runs; GPU publication is simulated in this headless test.

| Original direction | Old allowlist transition | Duration including1s settling | Actual path | Final distance beyond exact edge | Final speed |
|---|---|---:|---:|---:|---:|
|961 →972|Excluded →included|3.825s|7.379m|3.692m|2.870m/s|
|972 →961|Included →excluded|3.742s|7.250m|3.704m|2.704m/s|
|475 →1645|Excluded →included|3.317s|5.933m|3.552m|2.463m/s|
|1645 →475|Included →excluded|4.283s|8.694m|3.549m|2.989m/s|

All four traces have **zero boundary guards, zero obstacle guards, and zero invalid ground-query samples**. Each finishes with30consecutive ticks—0.25s—at least3m beyond the exact original edge, with four grounded wheels and original destination-sector ground available. The first pair retains four grounded wheels throughout powered movement. The second pair has at least three throughout powered movement. Initial neutral settling briefly has fewer grounded wheels, including zero-grounded samples in three attempts; this is preserved in the CSVs and is not described as continuous four-wheel contact from the initial placement.

The first passing edge for961/972 has original viewer-coordinate endpoints `(2266.125,146.08789,-1306.25)` and `(2268.75,146.08789,-1309.125)`. The first passing edge for475/1645 has endpoints `(2564.625,106.9082,-2004.875)` and `(2559.875,106.83008,-2002.0)`. The exact source row, endpoints, normals, initial/final positions, and full final vehicle telemetry are retained in the results. Both preferred pairs passed their first candidate; the test then stopped after two distinct bidirectional successes.

## Longer continuous-route attempts remain incomplete

The existing route controller also attempted original visual-mesh graph routes from the established sector141 spawn toward sections464 and244. A visual shared-edge graph establishes a candidate path; it does not establish collision clearance for the BMW.

| Attempt | Outcome | Last waypoint sector | Elapsed simulation | Last position | Streaming at failure |
|---|---|---|---:|---|---|
|Route toward464, `route-cp/route-check.txt`|Stuck at waypoint467 with obstacle guard|847, inside old allowlist|332.841s|`(1967.8698,149.7565,-1826.6924)`|20resident;66loads;46unloads; no stream error|
|Route toward244, `route-tc/route-check.txt`|Stuck at waypoint364 with obstacle guard|150, inside old allowlist|250.203s|`(1550.7448,143.8111,-2228.8877)`|20resident;49loads;29unloads; no stream error|

Both attempts stop **within the former Rosewood region**, with `boundary_steps=0`, grounded vehicle state, and `stream_error=None`. They record383 and382 accumulated obstacle/collision-guard steps respectively. The failures therefore do not demonstrate an artificial old geographic boundary; the existing render-based chassis obstacle guard blocks these specific controller paths before they reach the requested destination. No obstacle guard, collision response, or vehicle dynamics was weakened to make these routes pass.

The short bidirectional successes demonstrate that the retired allowlist boundary can be crossed physically at two original connections. They do not turn either failed long route into a pass. Continuous driving from the original spawn into all districts, classified tunnel/bridge/multilevel traversal, and full Rockport navigability remain unproven by these tests.
