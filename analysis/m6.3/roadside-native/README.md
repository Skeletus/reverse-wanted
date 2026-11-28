# M6.3 roadside props

The installed Windows executable was opened through REA with Ghidra selected. SHA-256 was `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. REA's decompile requests timed out. The explicit-seed Ghidra 12.1.4 run succeeded independently against that same executable and saved the functions under [exports](exports). The game installation was read-only.

## Identities and placement coverage

| Model | Primary solid | Attribute | Collision | Scenery placements | Smackable registrations | Admitted |
|---|---|---|---|---:|---:|---:|
| `XS_ChevrCnrA_1_00` | `f770a534` | `014a1c7d` (`mediummetalpost`) | `24e87a08` | 484 | 184 | 176 |
| `XO_BarrelRedW_1b_WH_00` | `9a144e3e` (alternate LOD `e70e8aff`) | `ae274928` (`oil_drum`) | `03d289bb` | 333 | 279 | 279 |

[Placement census](placements.csv) records each model instance by disk sector, scene, ordinal, native world position and exact registration offset where available. The sign and drum scenery span 76 and 57 disk sectors, respectively. Their 34027 registrations span 44 and 55 sectors. The 300 chevrons and 54 drums without these registrations retain the scenery path. Eight registered signs have non-unit transforms and remain outside dynamic admission. The seven visually distinct concrete arrow barriers are included in the census for identification.

## Physics recovered from original records

Ghidra functions `672050` and `66a890` select immediate children and exclude child flag `0x20`. Function `6a6e30` selects the bounds box when the collision walker admits no primitive. Function `488f70` checks strictly greater approaching normal momentum against the positive release threshold. Function `697050` dispatches `WORLD_DETACHED` once. Function `677540` requires both a hierarchy marker and a matching collision child before it creates a part.

- The chevron starts pinned with threshold 1 and mass 250. The root half extents are `[1.020, 3.325, 1.073]` and center `[0.405, 3.289, -0.450]` in renderer axes. The intact contact box is the `0x4e` post child with half extents `[0.111, 3.003, 0.120]` and body-local translation `[-0.822, -0.321, 0.872]`. The inertia diagonal is approximately `[1017.246, 365.288, 1008.002]`. Sequence `55333229` binds the original solids `c6499387`, `c6499386`, and `c6499385`, in that order. Their own collision records become box roots when detached. The final action hides the original after successful part creation.
- The drum starts unpinned with mass 100. The bounds half extents are `[0.461, 0.750, 0.466]`, center `[0, 0.748, 0]`, and inertia diagonal approximately `[77.966, 42.968, 77.502]` in renderer axes. No solid hierarchy or collision child binds the original sequence's part actions. The drum stays intact and receives translation and rotation through the prop solver.
- Both profiles use the original `vehicle_unaffected` byte and inherited gravity of -13. The sign's release test runs before the unaffected contact policy. These profiles retain their own centers, inertia, shapes, and sequence identities. The engine uses its shared contact and terrain solver. Native trajectories, all sound and effects, and the drum's non-part sequence commands remain unverified.

## Engine validation

The headless Prop Testing Grounds run used a BMW at 60, 120, 180, and 250 km/h, twice per object, then three passes each through 25 signs and 50 drums with 250 km/h initial speed. Isolated first-contact approach speeds were within 0.5 km/h of their targets. The sign removed its source and produced three bodies. The drum stayed intact, displaced, and transferred zero linear or angular impulse to the BMW. At the isolated 250 km/h sign impact the BMW exited the contact tick at 242.3 km/h. Peak prop-induced BMW yaw-rate change was 0.092 rad/s per tick.

The [tick trace](../roadside-impacts-final/ticks.jsonl) contains 21,120 fixed ticks with no rejected bodies or residency-blocked prop resolutions. The [process trace](../roadside-process-final/process.jsonl) records exit code 0, 233 MiB peak working set, 212 MiB maximum sampled private memory, and 55.1 seconds sampled CPU time. The tick p95 was 1.75 ms in this debug build, with at most 63 bodies and 17 broad-phase candidates per tick. Additional installed tests drove the BMW into the original sign in disk sector 154 and drum in sector 242 at 250 km/h initial speed. The sign fixture exercised the Rockport streaming fallback.
