# Original destructible candidate inventory

The runtime enables one verified storefront archetype at **two exact original
placements**, with six original fragments per qualifying collision. Both have
received actual BMW impacts in recorded original-world scenarios. Other candidate
counts below are not runtime support counts. The accepted 284 cone/pylon placements
remain a separate movable set; no candidate is admitted by appearance.

`inventory/runtime-support.json` records enabled support separately from resource
discovery and full native parity. Full M6.3C effect/policy acceptance remains
qualified by the milestone README and fidelity gaps.

## Source-bound candidates

The original `0x34027` registrations join global `0x34108` handles to exact scenery
scene IDs and placement ordinals. `inventory/candidates.json` preserves full
transforms, source offsets, collision keys, attribute inheritance and effect rows.

| Attribute | Key | Placements | Original sequence |
| --- | --- | ---: | --- |
| glass | 1d5f6d70 | 29 | glasswindow_seq d6e6c98f |
| storefront | cc712dd6 | 2 | glasswindow_seq d6e6c98f |
| wood_slat_fence | ddea5fea | 78 | wood_slat_fence ddea5fea |
| picket_fence | 04cb7a9c | 54 | genericsmackable f028f877 |
| chlink_fnc | e466f8c4 | 189 | genericsmackable_metal 9b351a25 |
| mediummetalpost | 014a1c7d | 1698 | metalpost_seq 55333229 |
| crate | 786ef95d | 654 | genericsmackable f028f877 |

These groups deliberately include distinct mechanisms. Shared sequence bindings
are stronger evidence than visual names, but do not alone establish destruction.
No large scripted Pursuit Breaker is admitted.

## Storefront resource chain

The two `storefront` placements use scenery `XO_Campus_BreakDoor01_1`, root solid
`94cdab18`, collision model `b49b5a9f`, and sequence `glasswindow_seq`. Native
`66b080` reads the owner's materialized attribute layout `+8` and passes the
sequence key to `6e9f20` (see native investigation).

The original L2RA `0x3b811` sequence leaf at file `0x10d400` has a flat CARP table
at `0x10d420`. It contains effect-name constants `sfx_glass_shatter`, `glasstrail1`,
`dustfall_lg1`, and `hitdust1`; these are resource dependencies, not substituted
sounds or particles. Its `el` action list contains ten type `c1af4fdd` records and
ten type `2554c48a` records. Six latter records refer to `glass_frag` (`fe7c4618`).
Four others name wood fragment attributes and do not match this storefront's
part markers. Native execution determines how missing markers are handled.

The root's `0x3410c` table at file `0x7a428` maps six referenced markers to exact
solid keys `b9585380` through `b9585385`, named `CAMPUS_BREAKDOOR_FRAG01` through
`06`. A seventh original part `b9585386` exists, marker `af50e189`, but is not one
of the sequence's six glass action references. The native final successful glass
spawn invokes whole-source hiding, removing that residual source part together
with the intact object; the loader retains the original action flag/order.

All seven fragment resources and the root mesh are in geometry sector **2268**,
STREAM file range `0x9503000..0x9545c80`. Spatial placement ownership remains
757/771. `inventory/storefront-contract.json` preserves bounded solid headers,
material names, raw vertex bounds and collision rows; the installed Rust test
also decodes the original mesh vertices and indices.

Fragment vertices are already in the parent's model coordinates. They must not
receive the child translation twice. The source collision children use flags
`0x6e` and zero thickness on one axis. Native `688660` floors decoded half-extents
at 0.025 before inertia construction; the typed loader applies that recovered
floor and preserves the original zero-width fields. This is separate from the
cone-only collision admission profile.

## Exact original investigation locations

Coordinates below use the editor/renderer's X/Y/Z convention, converted from the
original physics registration as `[z,y,x]`.

| Disk sector | Object | Editor position |
| --- | --- | --- |
| 757 | Campus break door | (780.4828, 207.5664, -3656.0872) |
| 771 | Campus break door | (675.9014, 207.5664, -3801.7378) |

Both original placements are enabled in the shared editor/standalone runtime.
At 60 km/h, actual full Drive scenarios produced one native release, six fragment
loads and hidden intact geometry for each, with unchanged static triangle counts.
Sector 757 has usable ground in its own collision set. Sector 771's door placement
is owned by 771, but its approach ground requires neighboring streamed sectors:
single-sector loading fails before simulation. The harness admits the full
Rockport world before testing 771; it does not manufacture ground or remove walls.

For manual testing use full Rockport streaming, move the BMW near the listed
doorway, wait for surrounding sectors to become resident, and approach its glass
face. Inspect the object as scene 717/instance 89 (757) or scene 731/instance 49
(771). Pause/Step should retain temporary debris; Stop/new Play restores the
intact source. Runtime movement must not appear in document Undo/Redo.

## Reproduction and implementation boundary

Run `python analysis/m6.3/destruction-effects/inventory/inspect_sequences.py`
and `inspect_storefront.py`. They read the installation and write evidence only
inside this directory. `sequences.json` contains 73 bounded original sequences;
`hierarchies.json` contains 133 original part tables. Source hashes are retained.

`nfsmw-formats/src/prop_hierarchy.rs` decodes table framing and preserves raw
hierarchy flags and duplicate marker names. It does not infer transforms,
visibility, collision policy, or a destruction state machine. Synthetic tests
reject malformed counts, truncation, ambiguous roots and offset overflow. The
installed test verifies exact original storefront joins and fragment geometry.

The read-only `rockport-assets/src/destruction.rs` loader joins the original
storefront profile, sequence, part hierarchy, collision rows and exact placements.
It exposes original mass/inertia/gravity and validates original geometry-owner
meshes. Catalog admission then joins exactly these two original placements;
`rockport-runtime/src/props.rs` and `destruction.rs` own temporary physics,
sequence state, rendering transitions and cleanup. `destruction_visuals.rs`
loads original fragment geometry/textures; particle textures come directly from
InGameB rather than the separate GLOBALB atlas alias.

The fragment contact observer is enabled: glass_frag dense+C is a relocated
pointer to `glasswindow_frag_seq`, despite its zero raw disk word. Native
IMPACT_1 actions resolve four immediate child effect markers. The enabled original
particle set uses keys 0384c271 (smoke alpha), 8aa12c5f (animated glass alpha) and
c9678ba8 (spark additive); no generic replacement texture is used.

The host contact solver and fixed-step particle scheduler retain documented
fidelity limits. Candidate groups outside storefront remain excluded from runtime
destruction. Discovery totals and successful host scenarios do not establish
synchronized original-game parity.

