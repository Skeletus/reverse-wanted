# Independent visibility coverage review

`coverage-probe.py` reads original L2RA directory records and scenery headers directly, without numeric disk-to-scene normalization. `coverage-results.json` contains exact ownership, unavailable IDs, unreachable package contents and exceptional coordinates. It independently consumes the previously decoded native visibility metadata.

| Samples | Points | Linked selector | Overlap | Own package has listed scene |
| --- | ---: | ---: | ---: | ---: |
| ground-candidates.tsv | 379 | 379 | 0 | 378 |
| road-route.tsv | 1538 | 1538 | 0 | 1538 |
| road-route-to-244.tsv | 1381 | 1381 | 0 | 1381 |
| road-route-to-464.tsv | 709 | 709 | 0 | 709 |

No sample requires nearest fallback. These are position/metadata tests, not clearance, visual residency, or vehicle-driving proof. Route samples may overlap each other. Python double precision is not an exact x87 emulator; none of these samples triggered ambiguity.

The exceptional ground candidate is disk1877 at viewer `[2980.7083,36.61133,-317.58334]`: selector1515 excludes its own scenes1837/1877. This is not an uncovered point; another scene may provide the authored visible road. Do not force every collision owner's scene visible based on this test alone.

Original directory has720 packages;606 contain scenery headers and947 unique scene IDs. The current content-checked exclusion of sky package2600 leaves605 registered world packages. Of these,601 are reached by at least one original visibility list. The remaining four have only these authored panorama model names:

| Disk | Placements | Models |
| --- | ---: | --- |
| 191 | 3 | PAN_CT_EverGTreesA_03, PAN_CT_TreesA_03, PAN_CT_TerrainA_03 |
| 194 | 2 | PAN_Island_CT_2a_05, PAN_Island_CT_2a_06 |
| 399 | 1 | Panorama_TC_City |
| 1593 | 2 | PAN_Island_1a_08, PAN_Island_2a_08 |

Their absence from lists does not establish missing roads or justify forcing them resident. Including sky2600,602 scenery packages are reachable through the listed/global scene IDs.

There are1129 unique listed IDs;187 have no actual scenery header.112 match resource-only directory packages.71 have no directory package. The other four match disk IDs whose only scene headers differ:265->225,551->511,764->724,943->903. These are exact header relationships, not a rule applied to other IDs. Native731870 skips absent scenery pointers; other resource consumers may use the same list. Therefore an unmapped scene reference is not by itself missing road geometry. JSON provides all exact IDs and resource sizes.

## Read-only source review snapshot

The initial `world_visibility.rs` parser row sizes, signed-byte range checks, polygon references and active counts match native evidence and installed data. `scene_owners()` reads actual scene headers correctly. Remaining differences observed before parent's ongoing revisions:

- `contains` adds an explicit cross-product tolerance boundary acceptance not present in native ray parity.
- Previous-region-first selection preserves immediate region stability but not the native full MRU list history; its comment should not claim exact equivalence.
- Parsed scene IDs are unsigned while native skips negative signed16 IDs. Installed lists contain no negative IDs, so current data is unaffected.
- Global2600..2699 scene inclusion in `tick` occurs even when there is no selected list; native's globals branch requires a selected list. Existing sky exclusion limits current impact.
- When no selector exists the planner permits all spatial candidates, although draw visibility remains filtered. Resource residency remains bounded; this is an implementation fallback, not native list-based selection.
- Camera-based selection and strict0.1 linear-unit nearest fallback were pending parent implementation during review.

No source edits were made by this review.
