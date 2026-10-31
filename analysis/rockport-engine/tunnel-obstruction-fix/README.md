# Highlands tunnel obstruction

Investigation date: 2026-10-31. Branch: `feature/rockport-engine`.
Target: viewer/editor XYZ `(1713.98, 229.13, -4314.65)`.
Original installation was read only throughout this work.

## Root cause and correction

The asset loader submitted auxiliary reflection enclosures as ordinary primary-view scenery. The streaming adapter then generated chassis/camera obstacles from those render triangles. This produced both a visible closure across the tunnel entrance and a physical barrier. It was not a corrupted road mesh, incorrect affine transform, missing CARP road, or a sector-boundary obstruction.

The correction affects **disk package 749, scenery scene 709**, with these exact authored records:

| Instance | Model index | Solid key | Solid | Submitted triangles removed |
|---|---:|---|---|---:|
| 39 | 15 | `4c89a506` | `RFL_CT_REFWALL_11` | 1,603 |
| 42 | 18 | `4c89a507` | `RFL_CT_REFWALL_12` | 1,064 |

Both placements have flags `00088042` and an identity fixed-point rotation matrix. Their original translations are preserved in `original-assets.txt`. The exact scene, instance, solid key **and** flags must match the local classification rule. No generic `RFL_` exclusion or tunnel-wide collision exclusion was introduced. The assets remain decoded and are reported as auxiliary-view enclosures; they are omitted from the current primary-view scene, so the existing obstacle adapter does not synthesize collisions from them. No original files were removed or changed.

The ordinary tunnel shell, road, posts, beams, pipes, lighting and all 638 decoded CARP triangles remain. In particular, scene 709 instance 43 retains its 204 shell triangles, and road instance 53 retains all 81 triangles. The road contact at the reported XZ is approximately Y=225.654, original collision model/instance 13, material `19db2f1e`. The reported Y is 3.476 m above this road; an unsupported diagnostic start at that height contacts an overhead beam and is not a valid traversal test.

## Original executable and asset evidence

`original-hashes.txt` identifies the installed executable and world bundles. Executable SHA-256: `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.

Fresh Ghidra exports in `native/` were obtained with the installed Ghidra 12.1.4, no automatic whole-program analysis, and the read-only `NativeTunnel.java` script. REA opened the matching executable, but its function operation timed out after 300 s; the separate live Ghidra bridge had no instance. Local headless Ghidra supplied the fresh successful exports instead. Failed attempts and successful scoped logs are retained separately.

* `4fae40`: constructs the scenery view descriptor. For view IDs 1 and 2 it adds bit `0x2` to the mask stored at descriptor `+0x84`. Reflection/shadow/other view mask handling remains in the export; this fix does not implement those passes.
* `6bfdd0`: registers the original views and invokes `4fae40`.
* `729120`: reads placement flags at `+0x18`, applies the per-view mask and rejects when `((flags ^ 0xffffff60) & view_mask & 0x080000ff) != 0`. The original alias handling for bit `0x40` is also present. For these two placements, bit `0x2` guarantees rejection for player views 1/2. Native inspection is static evidence, not a recording of the original game running.
* `original-assets.txt`: independently reads the original directory, scenery placements and solid records. Disk 749 is at stream offset `0x0f1d1000`, length 1,264,400. The two solids are at offsets `0x0f287fd0` (132,092 bytes) and `0x0f2a83cc` (51,016 bytes). Mesh draw flags are `00004000`, format 0; the decisive distinction is the **placement view classification**, not a guessed material flag.

## Physical reproduction and captures

The meaningful before/after comparison is `before-mouth-contact/mouth-contact.png` versus `after-mouth-contact/mouth-contact.png`. These use identical initial supported poses and the real streamed GPU renderer. The former shows the closure; the latter shows the open bore, retaining both walls, roof, beams and delineator posts.

At the entrance stop `(1751.0197, 228.79506, -4297.1714)`, yaw 1.2404358, the first blocking face is scene 709 instance 42, draw `ARC_Overpass_005`, triangle **22** (draw-local, zero based). `before-mouth-contact/legacy-obstacle-attribution.csv` records the existing adapter's closest-point contact at forward offset 0.05 m, front body sphere +1.25 m: `(1749.0635,229.66693,-4297.8477)`, distance 0.77028334 m, normal Y=-0.02837929. At zero offset the car is immediately before penetration; ordinary forward integration triggers the guard. The after trace travels 13.375 m horizontally in 720 ordinary fixed ticks with four grounded wheels at its final sample and no obstacle/boundary hit.

`tunnel_traverse` runs ordinary throttle/brake/steering at 120 Hz, with only the initial diagnostic pose placed. There are no intermediate teleports, velocity injections, contact overrides or physics changes. `make_route.py` derives lane waypoints from authored road triangles in packages 744 and 749. The 640 m route goes from X=1860 outside the eastern mouth through the bore to X=1250 beyond the western approach. A 3 m lane offset avoids the original centre-line delineator posts.

| Trace | Result | Travel | Obstacle/boundary guard ticks | Invalid wheel-query samples | Minimum grounded wheels after settling |
|---|---|---:|---:|---:|---:|
| `before-lane` inward | Blocked at eastern mouth | 111.014 m | 306 | 0 | 4 |
| `before-lane-reverse` outward | Blocked at same mouth from inside | 527.009 m | 311 | 1 | 3 |
| `after-lane` inward | Reached opposite route endpoint | 640.147 m | 0 | 0 | 4 |
| `after-lane-reverse` outward | Reached opposite route endpoint | 640.089 m | 0 | 1 | 3 |

The reverse trace has one invalid wheel query at tick 2113, `(1296.0521,214.38249,-4378.512)`, on the western approach before reaching the affected area. Three wheels remain grounded and four return the next tick. The baseline reverse run has the same single invalid sample; it is a pre-existing local contact limitation, not concealed or “fixed” by changing the BMW. Neither direction loses all valid ground contact. This limitation prevents claiming perfect four-wheel contact over the entire wider approach.

Confounding exploratory traces are retained explicitly: `before` starts at the reported elevated Y and hits beam instance 95; `before-supported` uses a heading toward the side wall; `before-traverse` follows centre-line posts and hits instance 17. They were **not** used to justify removing any of those legitimate objects. `before-aligned` and `after-aligned` are matched short supported drives at the reported XZ in both directions.

## Code and reproducibility

* `crates/rockport-assets/src/sector.rs`: exact two-instance auxiliary-view classification before render submission. Shared by editor and standalone.
* `crates/rockport-world/src/ground_world.rs`: installed-asset regression for preserved CARP ground, shell/road triangle counts, wall and ceiling ray hits, unobstructed entrance and fresh-loader reconstruction.
* `crates/rockport-runtime/examples/tunnel_traverse.rs`: finite diagnostic route and per-tick telemetry.
* `crates/nfsmw-formats/examples/tunnel_assets.rs`: independent original record/triangle export.
* `crates/rockport-assets/examples/tunnel_inventory.rs`: local inventory helper.
* `crates/rockport-editor/src/main.rs`: diagnostic-only `--tunnel-capture OUTPUT`, which visits 749 at the exact reported camera position, relocates to 141 and returns to 749, capturing real editor GPU output and load/unload counters without editing the document.

Set `NFS_MW_ROOT` to the installation, then use `cargo run --offline -p rockport-runtime --example tunnel_traverse -- OUTPUT_NAME [--reverse]`. Before generating a different route, retain the existing TSV and traces. Original export: `cargo run --offline -p nfsmw-formats --example tunnel_assets`, then `python analysis/rockport-engine/tunnel-obstruction-fix/make_route.py`.

## Verification status

All final checks passed:

* Workspace build: `cargo build --offline --workspace` (`build-final.log`).
* Strict Clippy: `cargo clippy --offline --workspace --all-targets -- -D warnings` (`clippy-final.log`).
* Workspace tests: **268 passed, 0 failed, 53 ignored** (`tests-final.log`). Ignored installed-asset/other scenarios are not represented as executed.
* New installed-asset tunnel regression: **1 passed**, including two independent disk reconstructions, unchanged 638 CARP triangles, retained road/shell counts, actual ground support, both wall ray hits, overhead beam hit and an unobstructed mouth ray (`tunnel-regression-final.log`). The earlier failed overhead assertion and corrected final run are both retained.
* BMW wall-control drives (`after-wall-control/`): both deliberately wall-directed headings still trigger the obstacle guard, finish with four grounded wheels and have no invalid queries. The wrong-heading exploratory fixtures thus become preservation controls after the correction.
* Actual editor GPU reload: **749 → 141 → 749**, no failed sectors or diagnostic errors. Loads 21 → 45 → 62; unloads 1 → 18 → 42. Both tunnel images have SHA-256 `c20a4d456249f88027b8333959700aebbd4ad2b9587d60ac320aab263e213f4c`. This is automated editor navigation/capture, not a claim of manual keyboard driving acceptance.
* `summarize.py` verifies both complete physical routes, zero post-fix guard hits, retained wheel contact, sub-0.25 m maximum fixed-tick movement (no hidden route teleport), unchanged pre-existing reverse query miss, wall controls, log results and the editor revisit images. Its measured output is `verification.json`.

No BMW physics, camera algorithm, audio, HUD, renderer or streaming architecture was changed. The editor change only adds a diagnostic capture entry point. The original installation was never written. Native multipass reflection rendering, full convex collision response and complete original-game visual parity remain outside this focused correction. No screenshot attachment was available in the chat, so all supplied captures in this investigation were generated locally.
