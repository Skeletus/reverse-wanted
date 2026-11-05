# M6.2 implementation and validation results

Branch: `feature/rockport-engine`. Date: 2026-10-31. Original installation was
read-only. Existing H8 functionality and the M5/M6.1 force equations were retained.
The supported static collision path is implemented. These results do not certify
exhaustive city coverage or original-game response parity.

## Delivered

Original CARP walls now decode into finite physical rectangles, independently of
render meshes. The BMW uses its recovered two-box/six-sphere wall-query union;
strip-body queries use provisional parent bounds. Swept contact generation and
mass/inertia-aware impulses produce linear and angular response, friction and
penetration separation. An independent bounded sector index, physical residency
pins and deduplication protect queries across streaming changes. No third-party
physics engine or engine/tire/suspension retuning was introduced.

Optional authored CARP-instance references retain document UUIDs through shared
Play/standalone preparation and streamed-world replacement. Unsupported assets
receive diagnostics. Editor inspection exposes geometry, actual compound bounds,
contact normals, penetration, material, sector/resource identity and impulses.
See [authored contract](AUTHORED-COLLIDERS.md) and [inspection](EDITOR-INSPECTION.md).

## Final acceptance evidence

| Check | Result and scope | Evidence |
|---|---|---|
| Workspace suite | 294 ordinary tests; rustdoc successful | `tests-validated.log` |
| Installed assets | 57 tests passed, including authored impulse UUID, streamed replacement and session lifecycle/document immutability | `tests-assets-validated.log` |
| Lint | All workspace targets, offline, warnings denied; exit 0 | `clippy-validated.log` |
| Application builds | Editor and standalone executable; exit 0 | `build-validated.log` |
| Original geometry, isolated OBB | 36 cases across sectors 141, 1957, 1763, 749, 944, 1053; seven reload/dedup checks | `validation-final/` |
| Actual BMW and suspension | Nine cases: low/high frontal, rear, left/right, oblique, sliding, persistent acceleration, airborne impact followed by landing | `driving-fixed/driving-results.txt` |
| Repaired passages | Both specified tunnels, both directions; no wall obstruction or boundary stop | `driving-fixed/`, `validation-final/` |
| Streamed road features | Five runs of 720 ticks; no invalid ground query, boundary stop or chassis contact after 120-tick initial settling | `feature-regression/summary.json` and CSVs |
| Editor GPU | Both repaired tunnels, leave/revisit, identical arrival/revisit viewport hashes; inspection panel visible | [GPU report](GPU-CAPTURES.md) |
| No-contact baseline | Complete accelerate/brake/steer telemetry byte-identical to retained H0 executable | `no-contact-comparison.txt`, `validated-simulation/` |

The isolated-body tests use original surfaces but do not exercise the complete
BMW compound or suspension. Synthetic mathematical tests cover additional corner,
multiple-contact, finite-edge, CCD and persistent-contact cases; they are not
substitutes for original-world driving. Sector 551 had no eligible local surface
and is an explicit coverage gap. The full-car persistent case runs 600 ticks and
settles near 0.0206 m/s linear and 0.00865 rad/s angular speed; airborne/landing runs
360 ticks and settles. Full contact, body and wheel/suspension telemetry is retained.

The repaired coordinates are `(1713.98,229.13,-4314.65)` and
`(151.33,222.22,-2030.25)`. Actual driving progress is respectively 19.90/15.38 m
and 14.20/18.50 m for the two directions. Initial upward support-strip contacts
at Highlands reflect level placement on a slope, not a wall obstruction.

## Road-feature regression and visual scope

The five named features come from the existing M6.1.5 checkpoints: college tunnel,
industrial elevated road, lighthouse bridge deck, and southwest upper/lower roads.
Each uses 120 settling ticks followed by 600 controlled driving ticks. Post-settle
travel is approximately 12.50–13.84 m; all finish with four supported wheels.
The bridge briefly has two to four supported wheels. `summary.json` contact and
query counts describe the post-settle interval, while `rows=720` includes settling.

Compared with `analysis/m6.1.5/map-fidelity/after-priority42/features`, southwest
upper/lower CSVs are byte-identical. College and industrial first differ at tick
50, bridge at tick 49, coinciding with a reported chassis contact during the
diagnostic drop. The old harness does not emit that contact's manifold, so its
exact source is not asserted. This new body contact changes the settling state
and later controller phase; no force parameters were changed. There are no later
chassis contacts in these three traces. These differences are disclosed, not
counted as exact baseline matches.

All five GPU PNGs were visually inspected: road, tunnel, bridge and distinct
elevation structures are present. The lower-road camera is close enough to crop
the BMW rear; a matched baseline is needed to attribute that presentation issue.
These captures reset to initial poses, so the CSVs, not the still images, establish
movement. Named district driving loops and every-street coverage remain untested.

## Performance

| Measurement | Result | Limit |
|---|---|---|
| Indexed query p95 | 4.1 microseconds | 1,080 isolated original-surface samples |
| OBB solver p95 | 17.8 microseconds | Same isolated fixtures, not full compound |
| Actual BMW physics plus camera tick | p50 0.1191 ms, p95 0.1797 ms, max 0.4033 ms | 1,620 scenario samples; excludes renderer |
| Maximum recorded penetration | 1.469 mm isolated; approximately 1.13 mm actual BMW | Tested fixtures only |

These debug-build measurements show no tick-budget problem in the tested cases;
they are not a statistically controlled whole-game before/after benchmark. Existing
42-package/384 MiB source-payload residency limits remain. GPU reports retain
load/unload and residency counters. Debug-inspection timings are separate from
physics timings. No unrelated performance changes were made.

## Native evidence and remaining acceptance

All 720 original sections were inventoried: 243,429 strip triangles and 45,815 wall
records, of which 37,470 are group zero. Bounded Ghidra/REA evidence identifies
`7844f0`/`772da0` wall decoding, `783b80` queries, `723d30` activation reset and BMW
child dispatch/transform routines. The original impulse path `698ea0` → `488f70`
is identified but not ported. Executable hash and exports are in [native evidence](native/README.md).

Host response, two-sided walls, angular CCD approximation and strip-body selection
remain provisional. Conditional gameplay activation, dynamic registry props,
child4's extra mesh and authored wheel support are not implemented. Severe squeezed
landings and deep initial overlap are not certified. See [complete fidelity gaps](FIDELITY-GAPS.md).
No matched original-executable impact measurements were performed. Manual full-city
acceptance is still required; the automated evidence must not be read as parity.

## Manual Rockport Editor validation

Launch `Run Rockport Editor.cmd`, open the existing project, and start Play. Enable
**Collisions**, **Geometry**, **Contacts / normals**, and **Bounds / chassis proxy**.
Approach original walls frontally, from the rear and obliquely, then slide along
them and hold low throttle against one. Pause immediately after impact and inspect
the last-tick contact material, source, penetration and impulse. Step advances one
1/120-second tick; Resume continues; Stop must restore the unmodified document.

Drive both repaired tunnel coordinates in both directions, leave their regions and
revisit, and repeat on bridges and upper/lower roads. Test authored supported CARP
references using the documented contract in both Play and standalone. Report a
defect with sector/resource, pose, contact telemetry and a capture. The overlay
toggle must never alter physical participation.

Historical failed runs remain for diagnosis; only the final logs above certify
this implementation. [Validation notes](VALIDATION-NOTES.md) explain the fixed
zero-time-contact stall, corrected assertions and earlier test failures.
