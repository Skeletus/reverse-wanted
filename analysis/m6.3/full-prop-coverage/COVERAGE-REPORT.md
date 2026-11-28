# Original resource coverage audit

This is a conservative census and support join, not full milestone acceptance.

- Scenery identities: 17,126; placements: 77,783.
- Physical registrations: 13,484; attribute/collision pairs: 265.
- Registered model identities: 280. Physics admission covers all registered placements of 170, some placements of 17, and zero placements of 93.
- Native scenery handles: 22,340. 8,856 have no physical registration. Their behavior requires evidence from another consumer.
- Authored scenery groups: 754. 22,340 handles belong to one group. The group record identifies a flag-control path; the event that enables each group remains unresolved.
- Gameplay VPAK contains matching names for 736 groups. The report retains entry names, source offsets, and literal '*' prefixes; reference strings alone do not establish activation timing.
- Unresolved registration-to-scenery joins: 0.
- Bounded collision resources: 488; distinct keys: 461.
- Generic chunk-parser rejection regions: 6; format-aware follow-up accounts for the outer carriers (FORMAT-BOUNDARIES.md).
- Runtime-admitted placements in supplied export: 9687.

| Subsystem | Verified placements | Percent of all scenery | Unknown |
| --- | ---: | ---: | ---: |
| discovered | 77783 | 100.0% | 0 |
| placement_decoded | 77783 | 100.0% | 0 |
| render_ready | 66410 | 85.378553% | 11373 |
| rendered | 0 | 0.0% | 77783 |
| correctly_placed | 0 | 0.0% | 77783 |
| collision_enabled | 9687 | 12.453878% | 68096 |
| physically_implemented | 9687 | 12.453878% | 68096 |
| destructible | 0 | 0.0% | 77783 |
| audio_enabled | 0 | 0.0% | 77783 |
| particle_enabled | 0 | 0.0% | 77783 |
| streaming_safe | 0 | 0.0% | 77783 |
| validated | 0 | 0.0% | 77783 |

Zero verified is not evidence of zero runtime support. Rendering, effects and streaming require their own measurements.
The all-scenery denominator includes roads, terrain and buildings; it must not be described as the final prop completion percentage.

Every archetype carries explicit blocker codes. All physical pairs preserve attribute and collision records, including unknown semantics.
PLACEMENT-COVERAGE.json preserves all transforms, ownership, visibility flags and complete physical registration evidence.

## Impact-triggered programs

The original traffic cable light and hydrant transition tables contain IMPACT_1 (4867478b). The cable light references sprkdir_lg1, and the hydrant references fountain1. Native routines 6772c0, 669e30, and 669d70 gate impact notification by contact and active sequence. The original scheduling of these two programs during a BMW collision still requires measurement. See ../destruction-effects/PARTICLE-NATIVE.md and DESTRUCTION-RESOURCES.json.

## Known implementation subset

Physics admission covers 9,687 placements and 172/265 registered resource pairs (64.90566%).
Existing storefront implementation covers 2 placements / 1 registered pair: original six-fragment destruction, mapped glass-shatter audio and a supported original fragment-particle subset.
Barrel detach sequences and original water emitters cover 415 placements / 2 pairs; CrashBarrel binds two fragments, WaterBarrel part actions are native no-ops. BMW impact/release audio is mapped; world/fragment material audio and matched native fidelity remain unresolved.
These implemented paths are retained explicitly in implementation_known. Complete effect coverage, streaming fidelity and original-game parity remain unverified; the validation columns above must not be read as absent implementation.

## Registered placement denominator

Registrations are the native object-loading population, not a proven exclusion of scripted Pursuit Breakers.

| Subsystem | Verified registrations | Percent |
| --- | ---: | ---: |
| discovered | 13484 | 100.0% |
| placement_decoded | 13484 | 100.0% |
| render_ready | 13484 | 100.0% |
| rendered | 0 | 0.0% |
| correctly_placed | 0 | 0.0% |
| collision_enabled | 9687 | 71.8407% |
| physically_implemented | 9687 | 71.8407% |
| destructible | 0 | 0.0% |
| audio_enabled | 0 | 0.0% |
| particle_enabled | 0 | 0.0% |
| streaming_safe | 0 | 0.0% |
| validated | 0 | 0.0% |

`render_ready` proves CPU scene assembly only. `rendered` remains unknown without observed GPU evidence.
Chunk framing failures include attributes.bin, which is separately recovered by the VPAK attribute decoder; six failures are not six wholly undecoded files.

## Scenery identity denominator

All placements must have subsystem evidence for an identity to count in the final column. Unplaced identities are excluded from this denominator.

| Subsystem | Any placement verified | All placements verified | Percent of placed identities |
| --- | ---: | ---: | ---: |
| discovered | 17126 | 17126 | 100.0% |
| placement_decoded | 17126 | 17126 | 100.0% |
| render_ready | 12723 | 12723 | 74.290552% |
| rendered | 0 | 0 | 0.0% |
| correctly_placed | 0 | 0 | 0.0% |
| collision_enabled | 187 | 115 | 0.671494% |
| physically_implemented | 187 | 115 | 0.671494% |
| destructible | 0 | 0 | 0.0% |
| audio_enabled | 0 | 0 | 0.0% |
| particle_enabled | 0 | 0 | 0.0% |
| streaming_safe | 0 | 0 | 0.0% |
| validated | 0 | 0 | 0.0% |