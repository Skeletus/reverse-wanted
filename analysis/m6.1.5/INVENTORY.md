# Original Rockport inventory

The installed `TRACKS/L2RA.BUN` directory contains **720 distinct resource sections**. Every directory entry was read using the existing bounded Rust parsers. This is a full asset inventory, not a claim that every resource section is an independently playable sector. Scene IDs can differ from disk section IDs.

`rockport-inventory.json` records every original section ID, stream offset/length, observed scene IDs, placement bounds, materials, parser results, and SHA-256 identities for the installed TRACKS files. `sector-inventory.tsv` is the compact table; `placement-inventory.tsv` preserves all model names and original-space bounds. The install was opened read-only.

Observed counts:

| Item | Count |
|---|---:|
| Directory entries / unique IDs | 720 / 720 |
| Sections containing scenery / scene records | 606 / 947 |
| Scenery placements | 77,783 |
| Sections containing solid packages | 657 |
| Solid records | 20,377 |
| Decoded visual vertices / triangles | 4,864,197 / 2,563,622 |
| Sections containing decoded collision strips | 379 |
| Decoded collision triangles | 243,429 |
| Retained unsupported convex records | 45,815 |
| Observed collision material keys | 18 |
| Sum of directory span lengths | 531,897,380 bytes |

These totals count stored records and do not measure unique rendered world geometry or runtime residency. Reused scenery, different LODs, and repeated placements are intentionally retained. Convex obstacle response remains unsupported and outside this milestone.

Two generic parser findings are retained verbatim in `decode-failures.tsv`: shared section 2400 contains `SKYDOME_XENON`, whose vertex format is unsupported; passing the entire 105,783,588-byte texture section 2500 through the generic solid parser hits its 64 MiB guard. The latter is not a missing scenery sector: the established scene loader treats 2500 as its shared texture dependency. Neither safety guard was weakened. No scenery parser or collision parser failed on any of the 720 entries.

## District and feature evidence

Authoring families `TRN_CT_`, `TRN_TC_`, and `TRN_CP_` occur in 181, 163, and 185 sections respectively, including mixed sections. These are observed asset prefixes, not recovered native district enums. M4's Rosewood interpretation of CT is supported by its retained landmark evidence; geographic district labels and boundaries must not be generated from integer section ranges. Other `TRN_` tokens include prop names and are not district candidates.

`authored-feature-candidates.json` inventories original names mentioning Camden, Rockport, tunnel, bridge, college, highway, and FWY. Use those occurrences to select further validation locations. A direction sign can name a distant destination, and a bridge-named prop can be a footbridge: the names alone do not establish an accessible highway/tunnel/bridge route.

Scenery transforms remain the existing signed fixed-point matrix (1/8192) and translation, original visual coordinates `[x,y,z]` to viewer `[x,z,-y]`. Collision triangles are already transformed by the existing CARP parser; its physical coordinates convert to viewer `[z,y,x]`. Inventory never substitutes scenery-space transforms for collision-space transforms.

## Collision connectivity evidence

`collision-shared-seams.tsv` and `seam-candidates.tsv` contain 4,183 observed cross-sector shared triangle-edge occurrences. Endpoints are rounded on a 0.02-original-unit XYZ grid; all three dimensions participate, so stacked roads are not joined just because their horizontal envelopes overlap. Flag-8 surfaces and steep/degenerate triangles are excluded using existing M6.1 semantics and a `|normal.y| >= 0.8` analysis filter. This is an independent geometric graph, not native streaming adjacency or native road navigation metadata.

After quantized duplicate triangle removal, the graph contains 241,808 near-horizontal triangles. The selected spawn-near triangle's connected component has 549 triangles in sections 141, 143 and 169. `collision-route.tsv` follows 58 shared-edge transitions to sector 143; it does not establish a route beyond Rosewood. Exact edge matching can miss T-junctions, collinear partial-edge seams and quantization boundaries, so this small component is **not proof that the physical map is disconnected**. Conversely, joining nearby envelopes would not prove traversability. Continuous full-map driving needs separate runtime validation.

## Reproduction

The full visual-road probe requested all 606 scenery sections. Its initial run loaded 604; section 2600 failed on the existing sky vertex format and section 1957 failed because structural ramp material `61a56b42` was unavailable. These loader failures are separate from the raw parser inventory and are retained in `visual-connectivity/road-load-failures.tsv`.

The probe found 178,608 unique named road triangles, 185 shared-edge components, and 438 cross-section pairs. The spawn component contains 166,054 triangles across 342 sections and all three CT/TC/CP authoring families. Its farthest-point route crosses 39 original sections in 1,538 points, from CT section 141 through mixed CT/CP section 972 into CP section 961 and onward to section 1561. `visual-connectivity/road-route.tsv` is compatible with the existing driving harness. Additional paths from 141 to observed TC section 244 and CP section 464 are `road-route-to-244.tsv` and `road-route-to-464.tsv`. `visual-connectivity/summary.json` records the route sector/family sequence and largest components. This corroborates substantial original visual-road continuity beyond the old allowlist, but does not resolve collision graph T-junctions or establish successful vehicle travel along that route.

From repository root:

```powershell
cargo run --manifest-path analysis/m6.1.5/inventory-tool/Cargo.toml --release --bin rockport-inventory
python analysis/m6.1.5/summarize_inventory.py
cargo run --manifest-path analysis/m6.1.5/inventory-tool/Cargo.toml --release --bin connectivity
cargo run -p nfsmw-sector-viewer --example rockport_roads -- 'D:/NFS MW/Need for Speed Most Wanted 2005' analysis/m6.1.5/visual-connectivity
```

The isolated inventory package depends on the existing formats crate; it does not add an alternative decoder. The full visual graph example is the prior Rosewood geometric probe with its requested section set supplied by the installed scene inventory.
