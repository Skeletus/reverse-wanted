# Original debris contract

The ordinary storefront candidate uses authored fragment actions, not procedural fracture or a generic explosion. See ORIGINAL-ROUTINES.md and native/exports/0x63b320.txt. Inventory files retain original action bytes, hierarchy and collision data.

## ESpawnFragment

Action2554c48a resolves through native dispatcher table index138 to631a50; event6254b0 has vtable8a75c0 and literal name ESpawnFragment at8a75c8. Event consumer63b320 resolves source identity, checks active part and existing fragment, creates a source through virtual5c, obtains child collision, composes local/world transform and invokes Smackable factory. Missing markers or denied factory admission skip the action; they do not justify invented geometry.

Disk word0 is action type. Words1/2 are hierarchy/collision marker keys; word3 is fragment attribute collection. Word4 is an unresolved relation/filter identifier. Word5 bypasses existing-fragment guard. Word6 is a context velocity multiplier. Word7 requests whole source teardown after success. Word8 clears an individual part visibility bit. Word9 bypasses the active-part guard. Word10 selects an alternate event path. Word11 requests simple-body selection. These map to event+08 through+30 respectively; context/source ID follows at+34. Keep raw fields for unsupported variants.

Glass sequence includes ten fragment actions, but storefront supplies only six glass markers:42e62a86,159241e3,4c1b1e37,4832ae9d,8395a1c1,863c2522. Other wood-roof/support markers are absent and must skip. All glass word6 values are zero: the script supplies no outward launch velocity. The final glass marker863c2522 sets word7, causing source virtual28 ->6778b0 ->6eec90. That routine marks the promoted owner dead, removes references and clears the source owner pointer, then hides original scenery. No seventh shard, persistent intact frame or replacement asset should be invented from unreferenced hierarchy rows.

## Motion and transforms

620b90 decodes signed quaternion shorts and translation shorts scaled0.001 from the child collision record;5cab00 composes child-local with parent-world transform. Original fragment vertices are stored in parent mesh coordinates, so a renderer must rebase them consistently instead of applying the child translation twice. Parent-local geometry and child collision center are distinct quantities.

62b370 creates the fragment packet with byte+50=false.6895a0 passes this as constructor argument4;688660 stores it at owner+100. Consequently684df0 does not apply the inherited glass_frag contact-release threshold to a newly created fragment. Fragment bodies start unpinned. `glass_frag` inherits mass100 and vehicle_unaffected=false; do not assign cone one-way feedback merely because it is debris. The existing native owner constructs inertia from full extents, mass, doubled box-inertia factor and attribute multipliers. Its25 mm extent floor is proven for body/inertia setup, not for the independent narrowphase shape.

## Lifetime and fidelity limits

Sequence3.0 is an action timer, not a fragment deletion timer. Native spawn admission can fail and full RBSmackable bodies can downgrade to SimpleRigidBody under existing recovered admission conditions. Precise fragment cleanup/retirement, collision sheet support and equivalent original-world simulation have not been established by this investigation. Source unload preserves hidden bits, not arbitrary fragment trajectories; new editor sessions must discard temporary runtime state without changing original assets. Any bounded reconstruction cleanup policy must be named provisional rather than attributed to the sequence duration.

## Recovered conditional retirement timer

A later focused pass closes the c141f7f8 consumer.66b080/677830 load the attribute float into sourceowner+d4.66af60(dt) checks d4>0, then sourceinterface virtual2c (672570) reads owner+68. When that byte is true, the full attribute duration is restored. Otherwise dt is subtracted; crossing<=0 clamps to zero and returns true.66afe0 invokes this owner update through virtual20 and calls source virtual60 on expiry. The generic fragment vtable8a9950 maps that slot to6f7070: it tears down promoted owner/render linkage, marks sourceinterface+14 dead and queues source disposal in989270 via6f4020. This is a conditional inactivity timer, not elapsed time since fracture. The byte is supplied by66b380 packet+4 and66adf0; its precise renderer/visibility producer remains unresolved. Calling it camera invisibility or sleep would overstate evidence. A runtime can implement the timer with an explicit externally supplied condition while leaving that producer unsupported.

### Renderer feedback closure (supersedes the producer gap above)

Source factory packet vtable8a94b8 points to66ac90, which hashes `SmackableRenderConn` (literal8a94d0).6f2540 obtains the lookup key from packet virtual0; its separate804c146e argument is not that registry key.88b4b0 registers74d6a0 ->742170. The connection lives at sourceowner+80 and publishes frame feedback through75abd0 ->6e9e40 ->6eec60 ->66b380.

75abd0 sets packet+4 true only if its render object exists, renderobject+28 is enabled, renderobject+20 is nonzero, and unsigned renderobject+1c >= renderobject+20.7536b0 writes global982b78 to+20 before view/culling tests (7536d6); successful rendering branches749be0/73b9c0 then write that counter to+1c (75389b/7538bd). Thus the condition means rendered in the most recent tested frame. It is a render-visibility inactivity timer, not a sleeping or radial-distance timer. Exact multiview scheduling, counter rollover and frame/simulation ordering remain unmeasured. A runtime lacking this feedback must leave the timer unwired or explicitly provisional; session/unload cleanup alone is not original timed-lifetime parity.

### Transform reference caution

The parent matrix passed to63b320 is source virtual3c, which in promoted source66b4a0 delegates to dynamic owner virtual64. It is not necessarily the original placement-origin matrix. Original promotion uses66b520 to add the root collision center. Consequently child record translation+8 must be composed with the promoted centered parent pose; substituting the placement origin shifts fragments. The renderer742170 subtracts child collision center+18 in render coordinates, and75abd0 rotates/adds this offset to the physical matrix. Validate the source root-center plus child-local translation against the child absolute center before baking parent-local fragment vertices.

## Runtime integration status

The source's six matching fragments now use their original visual meshes, child collision transforms, mass/inertia/gravity and initially-unpinned state. Resource decoding and renderer ownership remain separate from runtime physics. No cone one-way policy is assigned to glass: source glass_frag vehicle feedback remains its recovered two-way policy. Original script word6=0 produces no invented launch velocity.

Fragment-local IMPACT_1 sequences are implemented in fragment_effects.rs and described in DESTRUCTION-STATES.md. Their3-second action state timer does not delete fragments. Renderer feedback drives the separately recovered invisibility retirement timer. Ordinary sector/session cleanup owns fragments and their finite particle groups; particle trajectories store copied world values and cannot retain a dangling native body reference. Particles can finish their short lifetime after an individual fragment retires, while unloading the original sector owner removes the full owned group. This tail ownership is a host policy rather than synchronized original resource lifetime parity.

Original glasstrail1 emitter profiles and three original TPK textures now pass through the existing renderer's transient billboard mesh transport. Quads retain native size, color, tile UVs, rotation and descriptor alpha/additive blend selection. The camera-facing quad UV orientation follows6c1160 (UV.y increases with the camera-up corner). Within-texture depth sorting and cross-material ordering are host rendering policies; original D3D/frame scheduling parity remains unmeasured. No generic fragment model, smoke texture or landing sound substitutes for missing source behavior.
