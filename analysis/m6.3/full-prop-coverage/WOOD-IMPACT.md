# Wood impact programs

The shared Rockport and Testing Grounds sequence interpreter resolves `sfx_wd_furn_brk` on qualifying contacts with the following five intact models. Their 69 Rockport placements use the body dimensions and inertia below.

| Original model | Placements | Smackable / collision | Sequence | Half-extents, renderer axes (m) | Principal inertia, renderer axes |
| --- | ---: | --- | --- | --- | --- |
| XW_Wooden_SlatFence8M_2 | 17 | ddea5fea / c46a6f30 | ddea5fea | 4.389, 0.788, 0.266 | 69.170, 1933.408, 1988.427 |
| XW_Wooden_SlatFence4M_2 | 6 | ddea5fea / dff2e849 | ddea5fea | 2.357, 0.788, 0.175 | 65.157, 558.607, 617.639 |
| XO_ClipBoard_1b_00 | 26 | e92cf739 / 5f18277a | 4f57926a | 0.651, 0.977, 0.662 | 139.277, 86.205, 137.833 |
| XO_CoffeeTable_1b_00 | 8 | fb038822 / 12b39048 | f9cc659f | 0.747, 0.226, 0.390 | 20.318, 71.011, 60.909 |
| XO_TableRest_1b_00 | 12 | fb038822 / 3be9da3c | f9cc659f | 0.690, 0.543, 0.689 | 76.957, 95.082, 77.095 |

All five installed dense layouts specify mass 100, contact release 0, and response bytes `01 01 00 00`. The loader checks the exact original controller header, body specification, collision hierarchy, placement and inherited inertia. The first four use one root record. TableRest also has two `0x60` children. The shared collision traversal applies the original channel flags.

Each sequence's Default table contains IMPACT_1 (`4867478b`) and EXPLOSION (`ab556d39`), targeting Damaged (`819df67c`) via action `65410000`. In the BMW and world contact paths a positive resolved impulse and relative speed above 1 trigger the first event. The 3-second Damage action dispatches its start list once. A subsequent contact in the transitioning or damaged state leaves the source intact. Testing Grounds reset restores the initial state. Explosion production and original contact timing remain unresolved. [Contact dispatch evidence](../destruction-effects/PARTICLE-NATIVE.md)

Action 0 is EPlayObjectEffect (`c1af4fdd`), with name tag `63530001`, marker 0 and scalar 1. Each sequence resolves the tag to Effects `3e26e870`. The remaining 13 fence actions, 11 clipboard actions and seven table actions lack the required immediate-child markers. The separate 8 m fence with collision `dd9eeec4` binds two fragment actions. [Model action bindings](MODEL-ACTION-BINDINGS.json), [native marker and vector evidence](../destruction-effects/PARTICLES.md)

The Effects record at VLT offset `14af8` references Stitch sound `fbffb107/c79c81dd` at A152952. Array A95716 supplies six category-zero descriptor ordinals in order — 557, 558, 559, 551, 552, 553. Their original collision bank requests comprise 7, 9, 8, 7, 7 and 9 layers respectively. The inherited audio strength curve is `[0,1,0,0]`. Playback uses the owner position and the original action magnitude. Native spatial attenuation, global random scheduling and a matched recording remain unresolved.

The wood Effects node declares no sparse particle override. An inherited default group reference (`53fdef32`) exists on Effects/default, as it does on the glass sound. Its single original emitter is 598021c5 (dense offset A309248). Native presentation from that fallback still requires a dispatch trace. The explicit dust, spark, water and coin sequence actions fail their model-specific marker guards on these five models.

The installed dispatch regression exercised all 69 placements twice, checking subthreshold suppression, a single owner-relative sound, a live source body, repeated-contact suppression and reset. The offline bank regression played and drained all six variants at 48 kHz, checked finite nonzero output, and verified deterministic reset. Run `cargo test -p rockport-runtime --lib wood_ -- --ignored` with `NFS_MW_ROOT` set to the original installation.

## Models with bound fragments

The installed export contains 621 fragment-bearing placements across these ten models. Together with the five intact models, 690 placements bind the original wood sound.

| Collision key | Original model | Bound parts | Explicit particle effects |
| --- | --- | ---: | --- |
| dd9eeec4 | 8 m slat fence | 2 | |
| 82272e3b | PatioTableLB | 2 | |
| 8b282016 | PatioTable | 2 | |
| 1759b831 | ParkBenchB | 5 | |
| cc1d9870 | ParkBenchA | 4 | wooddust1, hitdust1 |
| 02087825 | CampusPanelStand | 2 | hitdust1 |
| 423ee0cb | Chalkboard | 3 | wooddust1, hitdust1 |
| 5a9aa529 | TrailerGate | 4 | |
| d8acce5e | Campus_Kiosk | 4 | wooddust1 |
| e0af64a7 | BusShelterD | 5 | |

Each part action resolves through its own collision marker, hierarchy index, solid and detached smackable profile. The final bound action removes the source. Detached parts process their own three-second state transition, with one owner-relative wood sound and no further locally bound marker actions. PanelStand and Chalkboard specify source mass 500 and contact release 500. Their detached bodies use the native fragment factory's initial unpinned state. The order of subrelease pinned contacts relative to IMPACT_1 still needs an original-game trace.

ParkBenchA uses effect tag 63530002 for wooddust1 and 63530003 for hitdust1. Controller 4f57926a shifts those tags to 63530003 and 63530004. All registered wood-dust markers use 7f05c3a0, and hit-dust markers use e94f3264. The marker resolution flag is one in these four resource actions. The loader verifies both the original name and Effects key. Absent immediate-child markers suppress the action.

Effects/e2ff9bc0 selects particle group 1c27e839 and emitters 746d82d5 and d32a536a. Effects/82492b58 selects a6d64ac8 and 746d82d5. Their sound references are empty. The first emitter uses 32 x 32 FX_SMK06_BLEND. The second uses 64 x 64 FX_GRASS01_BLEND_ANIM with a 4 x 4 atlas at 10 frames per second. The shared particle path reads each original emitter's curves, random ranges and lifetimes. The original scheduler initializes a 16-bit atlas phase, advances it by the truncated frame-rate increment and wraps it at the native threshold. [Particle creation and atlas phase](../destruction-effects/native/particle/exports/0x509b30.txt), [particle tick](../destruction-effects/native/particle/exports/0x508c30.txt), [frame selection](../destruction-effects/native/particle/exports/0x4febc0.txt)

The installed particle regression checks the animated emitter's texture, atlas tile changes, UV bounds and particle expiry. The runtime dispatch regression exercises representative fragment-bearing registrations and each detached child twice across reset, checks source teardown and looks for the original marker-specific sprites. The runtime uses reproducible host RNG and a bounded particle pool. Global cross-effect RNG order, native graphics-device blending equivalence, exhaustion behavior and matched original-game captures remain unresolved.


## Other nearby sources

The two seafood-place patio placements and the shack roof point to cf670e7b. L2RA stores that sequence as indexed descriptor 65450001 in the chunk containing seafoodpatio_frag. These props require the original EProcessAreaStimulus, ETriggerMomentNIS, EBreakerStopCops, ESpawnExplosion and EMomentStrm consumers. BusShelterB separately requires the tollbooth break sound and mixed glass, wood, oil and inert secondary controllers across its six detached parts.
