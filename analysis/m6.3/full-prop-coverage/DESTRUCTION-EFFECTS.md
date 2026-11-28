# Destruction, debris, audio and particles

The existing storefront program and the water/crash-barrel detach program are admitted through separate original resource contracts. It uses original resource-specific sequences, replacement fragments and recovered glass effect consumers. Its previous native evidence and limits remain in `../destruction-effects/`; this expansion does not replace them with generic effects. New generic movables preserve inherited original effect references. Barrels additionally emit the original waterbarrel_sm1 group; BMW material-impact and separate release audio now use the original bank/registry consumers; other material-event paths remain incomplete.

## Complete bounded resource index

`rockport_assets::prop_resources::PropResources` indexes every bounded sequence, hierarchy and collision resource in global L2RA independently of simulation admission. It retains original ordered actions, unsupported payloads, duplicate collision-key variants and opaque primitive tails. `m63_prop_resources` exports this typed index to `DESTRUCTION-RESOURCES.json`; it does not execute unknown actions.

## Water/crash barrel sequence

The exact `crsh_barrel` collection is `66e51513`. Its sequence `5a9dccc6` is `wtr_barrel_seq`, at L2RA file offset 1182720. It has the same recovered Default/Damaged transition framing as the storefront, including WORLD_DETACHED and EXPLOSION event keys, but a 3-second action and these eight ordered operations:

| Operation | Marker | Original dependency | Remaining difference from glass |
|---|---|---|---|
| Effect `c1af4fdd` | `cb4cfaf6` | tag `63530001`, `waterbarrel_sm1` | Original immediate-child marker and four-emitter group implemented |
| Part `2554c48a` | `0a90fed9` | `fc0aecfd` foundation, mass 100000 | Marker absent from these two model hierarchies: native no-op |
| Part `2554c48a` | `b91bad39` | null attribute; word 10 = 1 | Marker absent: native hierarchy guard returns before alternate factory branch |
| Part `2554c48a` | `159241e3` | `0dcefa6f` crsh_barrel_lid, mass 700 | Marker absent from these model hierarchies: native no-op |
| Part `2554c48a` | `4c1b1e37` | `0dcefa6f` crsh_barrel_lid | Marker absent from these model hierarchies: native no-op |
| Part `2554c48a` | `4832ae9d` | `0dcefa6f` crsh_barrel_lid | Marker absent from these model hierarchies: native no-op |
| Part `2554c48a` | `8395a1c1` | `0dcefa6f` crsh_barrel_lid | Bound Crash lid; original child contact masks and seven terrain points |
| Part `2554c48a` | `863c2522` | `4617c838` crsh_barrel_frag, mass 100; word 7 = 1 | Bound Crash body; successful creation acknowledges source teardown; 13 terrain points |

These exact action records establish fragment attribute references, not merely suggestive names. Crash-barrel solid `f56f2900` has a three-part hierarchy: root `9756df79`, marker `863c2522` binds solid `a0ab5a29`, and marker `8395a1c1` binds solid `a0ab5a2a`. Other action markers are absent from this hierarchy. Water-barrel solid `193de0f2` has no hierarchy in the bounded global table. Fresh 677540/66b020 evidence establishes hierarchy lookup as the first fragment guard. For this sequence, missing hierarchy/markers complete as no-ops, without fabricated fragments or source hiding. Water retains its released source; an unobserved alternative activation path is not ruled out by this bounded analysis.

The two collision resources are `af11a480` (water: two records) and `d52d2ff3` (crash: nine records). Intact collision uses native bounds fallback after child filtering; fragment boxes use their original dynamic/world masks. The tails decode as terrain point lists. See BARREL-COLLISION.md for the recovered traversal and body-local coordinate contract.

## Original effect closure

`python tools/m63_effects.py --all-smackable --output analysis/m6.3/full-prop-coverage/EFFECT-DEPENDENCIES.json` follows all original relocated smackable effect arrays. It recovers 109 Effects roots, 217 unique referenced/parent records and 13 environmental bank metadata entries with zero unresolved references in this bounded traversal. It does not decode arbitrary sequence-named particle dependencies or prove playback.

Barrel fields `18915735`, `d9c6cdfd`, `e3167336` reference Effects `da138b06` (`wtr_drum_hit_car`). Materials are `99da6531` carbody, `6e565f76` solid, and `eec2271a` default. The trailing floats 1/10 or 1/5 are now verified material-dependent severity normalization bounds. This effect references class/node `fbffb107/ab800960`, with low-band registry ordinals `[602,603,604]` and high-band `[605,606,607]`; these are registry ordinals, not direct ABK sample indices; the follow-up audio investigation retains the registry-to-bank joins separately.

BMW impact severity and registry/sample selection are now recovered and implemented, along with the separate water-release sound. See BARREL-AUDIO.md.

The barrel collision/marker/source-hide blockers are resolved for these two exact models. Runtime executes the shared state-machine framing with their original eight actions and per-fragment mass/inertia. Water particles use original Effects93793a27 -> group898ee059 -> four emitters and original water/smoke/spark textures; the recovered stored-acceleration branch is active. See followup/WATER-PARTICLES.md and BARREL-SEQUENCE-EVIDENCE.md. Emitter lifetime, sequence duration and visibility-based fragment retirement remain separate clocks.

Remaining boundaries: world/fragment material-audio dispatch, native spatial/channel scheduling, arbitrary non-barrel action/factory variants, original admission/scheduler budgets, precise host contact/retirement timing and matched audiovisual trajectories. BARREL-IMPACTS.json records reconstructed BMW contacts, fragments and water emission; it is not a native-game recording.

Large scripted Pursuit Breakers remain outside runtime admission. Positive release thresholds or suggestive names never qualify a resource as implemented destruction.
