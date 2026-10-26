# Rosewood streaming scope

The requested M4 scope is **Rosewood only**. `rosewood-region.json` and
`rosewood-sectors.tsv` provide a reproducible, explicit **174-section allowlist**.
This is an inferred reconstruction boundary, not a recovered native district
table. It does not prove every original accessible road is driveable yet.

## Evidence and selection

The original stream's validated 720-record directory and decoded placements
from M2 are reused without re-extraction or repeated decompilation. The probe
reads `analysis/m2/location-context.json` and `analysis/m2/sector141.json` and
records their source identities. Run:

```powershell
python tools/probe_m4_region.py
```

The placement survey observes 181 disk sections containing `TRN_CT_` assets.
Several independent observations support interpreting their spatial cluster
as Rosewood: the user-validated Colonial cafe scene in section 141;
Rosewood College direction-sign placements in sections 150/167 and elsewhere;
Highlander Stadium direction signs and stadium meshes; and a single connected
spatial cluster of all **129 CT-road-bearing section envelopes** when the
maximum horizontal envelope gap is 30 original units. The graph, exact bounds,
and landmark placements are retained in JSON. Direction signs are authored
assets, not proof that each sign is physically at its named destination.
Envelope connectivity is spatial corroboration, not collision continuity.

The executable's authoring abbreviations have not been recovered as a native
district enumeration. The following inclusion policy is consequently explicit:

- Include 167 sections with CT terrain and no TC/CP terrain in the retained
  survey (policy `core`). Some are prop-only companion sections.
- Include seven mixed transition sections that contain actual CT road
  placements: **223, 425, 948, 968, 972, 1615, 1645** (`boundary`). These retain
  the local adjoining road geometry needed at district edges. Their whole
  asset containers can include short TC/CP fragments; this does not authorize
  loading the adjoining districts' network.
- Exclude seven mixed sections where the CT contribution is only props or
  terrain and their roads belong to the neighboring authored group:
  **259, 263, 465, 475, 478, 1644, 1655**. Their complete observed name lists are
  retained for review rather than silently discarded.

The included section disk spans total **142,839,868 bytes**, before shared
global resource dependencies. IDs are not an integer range: lower-detail and
companion sections occur in multiple ranges. Do not use `100..199` or a numeric
ID prefix as the region boundary.

## Coordinates and spawn

Original coordinates are X/Y horizontal, Z up; viewer conversion is
`[x,y,z] -> [x,z,-y]`. The union of included CT road placement bounds is:

- Original minimum: `[-1466.375, 1105.75, 106.14453125]`.
- Original maximum: `[2698.375, 4586.375, 269.0546875]`.

Continue using the M3 user-validated spawn in section **141**, viewer
`[373,168,-2468]`, yaw `0.54` radians, with collision-ground snapping.
The TSV stores viewer-space section envelopes from the retained M2 placement
survey. The scene loader's complete inventory can supply tighter/more complete
live AABBs; the TSV is chiefly an auditable allowlist, not a recovered scheduler.

## Reused native streaming evidence

No new REA native session was opened: existing evidence answers the required
format questions, and the new work concerns regional reconciliation.

| Original address | Established observation | Retained evidence |
|---|---|---|
| `0x72bd60` | Directory chunk `0x34110`, 92-byte records, section uint16 at +8 | M2 `ev_3b8dfe3b09361e621e39bb75cda083841c2d84c61c8b5d0adb5c928794e7def6` |
| `0x72bf00` | Matching directory unload, clears pointer/count after `0x728730` | M2 `ev_d26782fb757dc6e042f62606a0bf1f2309a57dedb536ca33d918c08f9914a326` |
| `0x72c070` | Iterates 92-byte records, normalizes some section IDs after `0x724360`, links resource records at +0x58 | M2 `ev_31b5f1e0a847421e926bb78499bf29172eedd6ea2849b8ad07a00e4367522f1b` |
| `0x7311f0..0x7315f0` | Bounded assembly confirms scenery/model/placement loading | M2 `scene-loader-disassembly.txt`, `scene-loader-byte-validation.json` |

See `analysis/m2/function-index.json`, `analysis/m2/pseudocode/`, and
`analysis/m2/sector-findings.md` for full call relationships and pseudocode.
The current Rust distance/prefetch/LRU streaming policy is an independent
implementation choice. Native scheduler equivalence, exact district border,
original visibility/neighborhood dependency lists, and original collision
network semantics remain unresolved. Global solid/texture sections 2400/2500
are known reusable dependencies; per-section secondary dependencies must be
checked by decoding every included section, not assumed absent.

M4 acceptance needs runtime resource accounting, movement across sector
boundaries, complete allowlist decoding, and manual Rosewood driving comparison.
