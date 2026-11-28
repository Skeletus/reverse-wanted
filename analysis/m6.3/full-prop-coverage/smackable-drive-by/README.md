# Smackable drive-by audio and detach fragments

The installed PC schema stores the Boolean `IsWooshable` at smackable layout offset `0x1d`, field key `6f002423`. Case-sensitive vault hashing reproduces both the key and the adjacent `NO_CAR_EFFECT` key `1f989f01`. The generated class header supplies the spellings. [Class declaration](https://github.com/dbalatoni13/nfsmw/blob/main/src/Speed/Indep/Src/Generated/AttribSys/Classes/smackable.h), [installed schema](../raw/attributes.json)

Ghidra places the PC consumer at `004e5da0`. It checks sound enablement and model visibility, retrieves the model attributes through virtual slot `+44`, then verifies the smackable class at `004e5df0`. A zero value read at `004e5e10` branches to cleanup at `004e6027`. A nonzero value permits camera/car spatial tests and audio message dispatch. The field controls drive-by sound eligibility independently of contact impulses. Other resources with this flag enabled still require reconstruction of the listener tests and original sample routing. [PC Ghidra export](0x4e5da0.txt), [drive-by consumer](https://github.com/dbalatoni13/nfsmw/blob/main/src/Speed/Indep/Src/EAXSound/States/Managers/STATEMGR_DriveBy.cpp)

Of 181 installed smackable collections, 34 set the flag to zero. Eleven occur in 29 physical registration pairs at 281 placements. Six of those pairs use a 15-action sequence whose every action misses its marker. Each source has mass 100, detach force 1 and `NO_CAR_EFFECT=true`. Four other pairs bind only fragment actions in that sequence. [Action and marker audit](../MODEL-ACTION-BINDINGS.json)

| Original model | Attribute | Collision | Original placements | Admitted | Bound fragments |
| --- | --- | --- | ---: | ---: | ---: |
| XO_Rake_1b_MK_00 | c071fa7b | 8e73f29b | 17 | 17 | 0 |
| XO_ShoppingCart_1b_MK_0 | e466f8c4 | 0ca673c9 | 39 | 39 | 0 |
| XW_OilLinkGateA_1b_BK_0 | e466f8c4 | d8a4cfc3 | 65 | 64 | 0 |
| XW_OilLinkGateA_2b_BK_0 | e466f8c4 | 7334af6e | 34 | 34 | 0 |
| XW_PrisonWallS_1a_00 | e466f8c4 | 76308e15 | 7 | 5 | 0 |
| XW_PrisonWallC_1a_00 | e466f8c4 | fe12c9f0 | 10 | 8 | 0 |
| XW_CondoGate_1b_00 | 6d9d6530 | 5ebbfe60 | 4 | 4 | 2 |
| XO_BwBinoculars_1b_00 | e01b8839 | 6df95f83 | 21 | 19 | 2 |
| XW_PrisonWallD01_1b_00 | e466f8c4 | 44822cf8 | 15 | 15 | 1 |
| XW_PrisonWallD02_1b_00 | e466f8c4 | f02cf35a | 4 | 4 | 2 |

All ten catalog representatives made BMW contact, released once, produced the expected number of fragment uploads, maintained finite body state and reset to their starting pose. The shared runtime admits 209 of 216 Rockport placements. The seven excluded placements exceed the native promoted matrix tolerance of the rigid solver. Per-model counts and original row offsets are recorded separately. [Marker-skipped BMW runs](six-lane.log), [fragment BMW runs](detach-lane.log), [excluded placements](placement-counts.json)

## Children of the four fragment sources

Sequence `9b351a25` transitions on WORLD_DETACHED or EXPLOSION. The final bound action hides its source after successful part creation. Prison wall D01 binds action 11. D02, condo gate and binoculars bind actions 10 and 11 in order. All seven children resolve original solids, collision resources and the `6d9d6530` collection, with mass 150 and detach force 150. Spawned children start unpinned. Each child references the same sequence, but its hierarchy is a leaf, it has no separate hierarchy and all its collision children have zero marker keys. Its secondary sequence therefore has no bound part, effect or explosion. The loader checks all three conditions per child. External explosion delivery and direct original-client trajectory comparisons remain pending for these four models. [Collision, hierarchy and sequence resources](../DESTRUCTION-RESOURCES.json)

The condo gate has zero source X half extent and two intact child records with flags `0x6e`. Both children are disabled during intact traversal, and the root's geometry mask is zero. The PC fallback `6a6e30` uses the body half extents floored by `688660`, giving 0.025 m on X. After detachment the two children register their own original positive box extents in their respective body frames. [Native fallback evidence](../BARREL-COLLISION.md)

## Parked-car investigation

The installed controller `90c07483` occurs on 69 CarbodyA, 62 CarbodyB and 69 Minivan placements. Its 15-action framing, three-second duration and WORLD_DETACHED / EXPLOSION transition match the detach controller. All effect and explosion actions miss their original markers. The two car bodies each bind one original 500 kg body fragment. The three body fragments reuse the parked-car collection. All three child hierarchies are leaves and their immediate collision children contain only zero markers, precluding secondary part, effect or explosion dispatch. The two minivan tire children use `89b6d9fa` with zero secondary sequence. [Installed parked-car comparison](parked-comparison.json)

All three sources and their body fragments reference `rigidbodyspecs/4def9a87` at file offset 68080. They require two-way contact, 500 kg mass, detach force 1000 and gravity -20. This 257-byte spec differs from the ordinary smackable in 14 scalar values across six schema fields. Linear drag is (1,1,1), angular drag is (0,0,0), ground elasticity is (0.2,0.1,0.2), and object and ground friction pairs are (0,0) and (0.5,0.5). The shared kernel supplies one gravity per body list. Its contact adapter lacks per-prop ground elasticity and friction. Using the ordinary body would change contact, roll and rebound. The installed regression checks that the parked collection remains outside ordinary admission. [Exact values and schema keys](parked-comparison.json), [field spellings](https://github.com/dbalatoni13/nfsmw/blob/main/src/Speed/Indep/Src/Generated/AttribSys/Classes/rigidbodyspecs.h)

Minivan action 4 requests whole-source teardown before tire actions 10 and 11. Action 11 requests teardown again. The PC queues individual event records via `631a50`. At execution `63b367` resolves the source ID again, `63b39d` checks part visibility and `63b41a` queries the current source transform for each event. The first successful teardown clears the promoted source through `6778b0` and `6eec90`. The transform reader `66b4a0` takes a different path after source byte `+b8` clears. Whether the two queued tire events still resolve and which post-teardown pose they receive remain open. All 200 parked-car registrations remain pending. [Original handler](../../destruction-effects/native/exports/0x63b320.txt), [checked instructions](parked-minivan-source.asm)
