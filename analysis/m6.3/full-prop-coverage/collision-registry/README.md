# Collision registry and impact fragments

The two missing slat-fence keys resolve to five ordinary registrations. Neither key occurs in an installed collision table. The dumpster resolves to its four-record resource and can use its two native fragments.

## Native collision lookup

Ghidra disassembly of the installed speed.exe is in [native/exports](native/exports). Loader `687240` inserts each `8003b900` table at the front of a resident list. Constructor `6870e0` visits children in disk order. At `6871af–6871b8`, an existing key and nonnull pointer skip insertion. Lookup `681340` returns the first resident table match. `66a7d0` fixes tail pointers and preserves the resource key.

The Rockport table at L2RA.BUN offset 1,184,040 has 405 children. GLOBALB.BUN adds 83. Their 488 records contain 461 keys. All 27 duplicates occur in the same Rockport table as their first variant. Runtime and inventory select the first record within each table. If future files supply the same key from different tables, the offline loader requires resident-order evidence.

The first dumpster resource `f52b1011` is at header offset `0x121bd0`. Its four records include the lid, body, and lid's nested collision box. The later single-record header at `0x13c580` repeats the root bounds. Selecting that later record previously suppressed destruction on all four dumpster placements.

## Fence search

The [carrier scan](installed-carriers.tsv) covers 3,090 installed files (3,789,878,600 raw bytes) and 30,710 successfully decoded JDLZ/HUFF wrappers (3,679,676,390 decoded bytes). Every four-byte position was checked for either little-endian fence key. Four bounded tables were found, comprising Rockport, GLOBALB and two additional copies of GLOBALB inside GlobalB.lzc and GlobalMemoryFile.bin. None contained either key. Fifteen candidate compression signatures failed framing or decoding in FrontB.lzc, InGameB.lzc and gameplay.lzc. Other compression formats and live-generated resources remain outside this search.

All ten key hits occur in STREAML2RA.BUN. Each is a registration's two repeated words at offsets +0x20/+0x24. Sector 649 has two registrations of solid `604903f4`, attribute `ddea5fea`, collision `bab2fd8b`. Sector 750 has three of solid `74072f13`, attribute `60009ce5`, collision `1c194c84`. Both have the truncated name `XW_Wooden_SlatFence_Pos`. Neither a similarly named solid nor its world bounds identifies the missing collider. Native `681540` returns null on failed collision lookup. At `681675–681692`, the registration loader sets bit 0x10 on the associated handle and refreshes visibility when creation returned null. The five entries retain their original catalog and placement evidence. Confirmation of the actual visibility in a running 2005 game remains pending.

Reproduce with `cargo run --offline --release -p nfsmw-formats --example m63_collision_carriers -- "<game-root>"`. The original installation is read-only.

## Original impact program

Sequence `f028f877` accepts IMPACT_1 (`4867478b`) and EXPLOSION in its Default transition. Its 13 on-start actions include six ESpawnFragment entries, six EPlayObjectEffect entries, and one marker-bound ESpawnExplosion. Each source pairs its exact hierarchy root/child marker with the immediate collision child. Unbound effects and explosions produce no requests. The admitted children bind original full rigid bodies, original fragment solids, and zero secondary sequences. The final bound fragment requests source hiding after successful creation. The runtime handles qualifying solver impacts and restoration. External explosion delivery and original-game capture parity are pending.

All 16 registered model triples with this sequence and only bound fragment actions have recovered source and fragment geometry across 1,340 placements. Of these, 911 spawn five fragments, 320 spawn two, and 109 spawn four. All 54 fraternity picket placements bind five. The toll-booth arm inherits the inertia field fb19212f from largewoodenpost cf354f10, descriptor flags 5. Ghidra 454810/454190 returns the relocated field pointer, and 688a75–688a7a read its three floats (1, 1, 1). All 89 toll-arm placements qualify. The [toll-booth lane](toll-arm-lane.log) records one contact, one release, two original fragments and successful reset.

The fraternity picket's selected fragment boxes have flags 0x6e and several have zero X thickness. 699ea0 adds the source body's zero padding. [6969c0 and 696c90](planar-primitive/exports) store the original extents and register the primitive. The dynamic and static swept separating-axis tests use projected extents and divide by motion along each axis. Sphere distance uses the clamped closest point. The solver uses all existing contact tolerances and its bounded contact budget. One zero extent supplies a rectangular contact surface, with the positive native inertia-size floor kept separately. [Vehicle regressions](planar-vehicle-regression.log) cover finite contact from both sides, exact time of impact, misses within the inertia-size floor, and original zero-width terrain/obstacle contact. BMW/editor volume validation retains its existing constraints.

The barbecue has three body siblings sharing marker 863c2522. Native 66b020 and 66a6a0 each return the first matching sibling in source order. The original body and lid are therefore selected once, and the two later barbecue attachments sharing the body marker stay unspawned.

The picnic table's two direct terrain-probe parts use lists 1 and 3. All 32 homogeneous vectors have w = 0. Their root quaternions are identity, and their nonzero translations therefore contribute zero. Ghidra 66aa6a/5c8cc0/4fa510 establish the inverse rigid part transform for direct-root probes. Immediate child probe lists retain their original frame.

The runtime validates each original binding and reports placement diagnostics. [Program validation](impact-programs-planar.log) checks each admitted model's event routing, command order, source-hide acknowledgment, and reset. The [fragment catalog lanes](impact-lanes.log) exercise 14 distinct targets, including the dumpster, barbecue and picnic table. The [toll](toll-arm-lane.log) and [picket](picket-lane-current.log) use separate focused lanes.
