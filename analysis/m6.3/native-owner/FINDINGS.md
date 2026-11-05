# Smackable owner investigation

Evidence target: installed `speed.exe`, SHA256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. Original executable read only. Ghidra12.1.4 explicit seed disassembly with no automatic analysis. `exports/*.txt` retain assembly, bounded references and unrefined pseudocode. Pseudocode with stack-recovery warnings is not a parameter type contract; selector claims below use assembly.

## Confirmed registrations

- `887890` hashes `Smackable` at8a7c9c, installs factory6895a0 at92c5b0, links descriptor92c5ac into registry92c66c.
- `8878d0` hashes `RBSmackable` at8aaa04, installs factory67f600 at92c4dc, links descriptor92c4d8 into registry92c660.
- Raw pointer search is separately retained in raw-seeds.json. Raw occurrences are discovery seeds, not independent proof of xrefs.
- `6776c0` builds a transform-bearing spawn packet, supplies an interface pointer at packet+54, sets byte+50=1 and byte+58=0, hashes Smackable and invokes its matching registry factory. Its optional branch queries world position via789870 before spawning. Broader caller meaning remains unresolved.

## Owner factory6895a0

Factory input packet reads transform at+10 (64 bytes), byte+50, object interface pointer+54 and byte+58. Interface virtual+44 supplies collection identity for407cc0. Interface virtual+40 supplies collision packet. Missing collection or collision packet rejects creation. It loads layout+14 and rejects values not greater than executable float8a92d4 (`9.999999974752427e-7`). Allocation is0x14c bytes; constructor688660 returns object; factory returns its+2c interface.

Attribute ee0011e3 (bool fallback size1) OR input packet+58 selects constructor argument6, which selects SimpleRigidBody. A callback search using668430 produces constructor argument7. In the non-simple branch argument7 true chooses RigidBody, false chooses RBSmackable. Original count92616c>=20 consults684db0 before rejecting ordinary creation. This is a conditional admission gate, not proof of a universal20-prop budget or activation radius. Further world admission calls6ed260/6ed390 select based on the simple branch; their meaning is not established here.

## Owner688660 (existing retained M5 evidence)

`analysis/m5/ghidra-rigidbody/0x688660.txt` is reused without modification. Seven stack arguments, RET0x1c. Attribute wrapper argument2 is constructed at owner+d0 by669910, layout pointer owner+d8. Collision packet argument3 retained owner+108. Argument7 retained owner+111. Selector at688b05..688cd8 creates SimpleRigidBody OR RBSmackable/RigidBody with EffectsSmackable. This directly disproves a single uniform physical backend for all props.

Collision packet signed int16+10/+12/+14 scale0.001 and floor0.025 produce half extents. Layout+14 supplies mass. Inertia combines squared full extents with1/12 and mass, then doubles each component. Optional fb19212f positive component multipliers apply separately. This arithmetic is confirmed for this owner; asset-to-owner reachability must still be proven individually.

No destruction threshold, sleep rule, precise placement-to-collision join, reset policy, or original runtime trajectory is established by these exports. In particular layout+18 and byte fields+1c/+1d must not acquire meanings solely from their positions or current values.

## Full rigid-body inheritance and bounded degradation

`67f600` allocates0x148 and calls `67b7d0`. The latter invokes base constructor `6b59f0` then installs vtable8a98d0 and increments92616c. `rbsmackable-vtables.txt` contains original pointer bytes: primary+2c=6a7050, +30=6bb770. These match the independently recovered base rigid-body registry callbacks in the M5 evidence. RBSmackable therefore shares the previously recovered integrator. This does not establish all collision/material parameters or event parity.

Primary+28=68ba20 is no-op; +34=68b9e0 copies body-spec+20 vector into contact result+bc/+c0/+c4. The raw bounded objdump is retained in rbsmackable-overrides.txt; ignore the trailing incomplete instruction at the artificial range boundary.

The count>=20 fallback now has concrete interpretation: `684db0` walks array9357bc/count9357c4, invokes `684c60` until one succeeds. `684c60` requires owner+114 nonnull, owner+111 zero and6ed390(position,1) true. It copies body vectors/scalars plus transform, hashes SimpleRigidBody and creates that component via66fd50→684bb0. This is evidence for eligible full-body downgrade to simple simulation, not a universal object deletion rule. Exact eligibility distance and eventual component retirement remain unproven.

`407cc0` copies the supplied collection using4523c0 and supplies32-byte layout fallback. It contains no CE70D7DB constant. Class binding still needs the source interface virtual+44 consumer/source; matching32-byte structure alone is insufficient.

## Reproduction

From repository root run `python tools/run_m63_owner_ghidra.py 0x887890 0x8878d0 0x6776c0 0x6895a0 0x407cc0 0x67f600 0x684db0 0x67b7d0 0x684c60`. The script reuses the read-only M5Focused.java exporter and creates/deletes only its new native-owner/m63-owner temporary analysis project. Workspace-local Ghidra settings remain under native-owner/home. It does not modify the executable or existing M5 evidence. headless.log records only the latest run; exported per-seed evidence retains target SHA and method.

## Placement-to-class/collision binding recovered (supersedes earlier gap)

Native leaf34027 loader6829d0 aligns payload via `(chunk+0x17)&~15`. Header signed16+8 is sector ID, signed16+c count.6828d0 traverses records atheader+10, stride0x40.681620 reads record+28 as smackable collection key and looks it up via455960 in global926180.66b690 initializes that global from classCE70D7DB via455bc0. Thus placement-to-smackable-class binding is confirmed, not inferred from names or matching layout size.

681540 looks record+24 up in collision registry92c5b8 via681340; requires positive model count and selects its first model atresult+10. It allocates0xf4 and invokes67bc20 with record, collision model, collection, retained hidden bit. Record+2c is scenery handle, resolved by723c90 as global9a3a64+6*handle. The6-byte row has signed16 sceneID and placement ordinal at+0/+2, flags byte+4.67bc20 resolves scene via723d80, placement64-byte row, model index signed16+3e, then model72-byte row+44.66b730 similarly finds first nonzero model resource key among+18..+24.

Source owner67bc20 derives from6722c0, installs source interface atowner+34 with vtable8a9dd8. Its virtual+40 points66ade0 (returns[interface+24]=owner+58 collision model); virtual+44 points672690 (returns interface+70=owner+a4 attribute wrapper).6722c0 constructs that wrapper from the passed collection using6698a0 at672384. This closes the join to6895a0 and the dynamic owner's mass consumer688660. Collision packet and attribute collection are explicit source inputs.

The loader also respects record flags+34 against gameplay mode masks. Runtime source owner resides atrecord+38. This mapping does not establish support for every mode or every archetype.

## Native unload/reload retention

67c040 dispatches leaf34027 unload to67bf80. It stores clock6e8de0/global9885d8 in the sector cache. For the first2048 records it preserves scenery handle flag0x10 as a bitset, deletes resident source owners through virtual0(1), and zeroesrecord+38.6828d0 reload tests currentclock againstsavedclock+180.0 (float8a9330=0x43340000) and clears64u32 bitset words when expired, except a game-state override branch. Remaining bits are passed into681620/67bc20; retained hidden rows set scenery flag0x10 and owner+ec=0. Thus the native policy preserves a hidden-state bit through unload, not arbitrary rigid-body velocities/poses. Clock units and override semantics still require scheduler confirmation before claiming measured180-second parity.

## Explicit local collision center and placement origin

`source-events.asm` at66b520 is the source transform query that builds a collision-centered matrix: it reads signed16 collision model+18/+1a/+1c, multiplies each by float890d60 (0.001), rotates the vector via401670, and adds source pose translation+10/+14/+18 into matrix+30. These fields are distinct from the collision model translation shorts+8/+a/+c. Asset inspection reports cone center[0,370,0]mm and pylon[0,705,0]mm. The local center is therefore recovered data, not an assumed half-height shift.688660 itself passes spawn matrix and its+30 translation into RBSmackable creation at688bc0..688c24; it does not supply evidence for adding a second center offset. A reconstruction can maintain source mesh origin and explicit collision local center separately; parity of the dynamic body center convention still needs its base constructor consumer checked.

## Trigger-driven promotion and one-time hide

Fresh exports63b790,63b940,7668a0,677830,6778b0 retain complete bounded assembly and pseudocode.63b790 resolves source identifier event+14 in registry930514, checks source virtual+20 for an existing dynamic owner, and constructs the Smackable factory packet with a transform and source pointer. Factory failure or existing owner can set attached trigger flag100.63b940 queues a40-byte event via920390 and forwards current trigger context91f1b0/91f1b8.7668a0 clears25dwords of global trigger context91f170, writes source position and context, then dispatches trigger resource+18 through633f40. This establishes an event/resource-driven promotion path; it does not prove a universal contact speed or impulse threshold.

677830 and6778b0 hide linked scenery only if source ownership exists and its intact/visible flag is set, then clear that flag. These provide one-time source hiding evidence, not complete fragment or breakage behavior. Earlier6776c0 is a different source subtype (raw vtable8a9d88 installed by67baa0), and must not be presented as the ordinary streamed scenery activation callback.

## Collision admission limitation

RBSmackable body+68 uses vtable8a971c; its+8 entry is6a6da0, the same base admission mapping. That routine rejects collision models with(rawflags &0x0e)==0 before selecting transform variants via40/80. Cone rawflags40 therefore does not establish admission to the already-reconstructed BMW world solver. Native alternate ground/world handling remains unresolved, and any direct reuse for cones must be documented as a provisional collision integration.

## Gameplay mode exclusion mask

6e8df0 is a direct read of988e04; its sole direct writer in the executable disassembly is6fc40a, storing initialization argument2. Caller662a28..662acf sets2 for735620 online condition,1 for player-context91cf90+12c bit4 together with context byte0==2 (or a special926064 branch), and0 otherwise. The same caller explicitly chooses the string CareerGame at8a8f48 only if context+12c bit1 is set and the mode1 condition is false. Therefore CareerGame initialization passes mode0 and the6829d0 loader does not add exclusion bit1 for that initialization. QuickGame and OnlineGame are separate literal strings at8a8f3c and8a8f54. The mode1 enum's exact name remains unproven.6e8d10 returns only whether active simulation context9885e0 is nonnull. Retained simulation-mode-init.asm and simulation-mode-store.asm preserve this chain; original assets remain read-only.

## Contact release threshold (layout+18)

New exports6b5650,697020,6982a0,488f70 close a physical consumer chain.6b5650 registers interface4039c0 at rigid body+50. RBSmackable installs vtable8a9770 there; slot+60 is697020. The call in684df0 uses layout+18 only when owner+100 is true and the value is nonzero, clamping negative values to zero.697020 sets state+1c bit2 and stores the scalar at body+10c.6982a0 transfers that scalar to temporary collision representation+cc and sets+c8=true (with other-body and body-spec conditions).

Solver488f70 treats+c8 as fixed/pinned in effective mass selection. At48962d and489808, a positive+cc is compared with the negative approaching normal relative momentum: relative contact velocity dotted with contact normal, multiplied by effective mass and negated. When this exceeds+cc, it clears+c8 and switches back to reduced mass mA*mB/(mA+mB). Thus layout+18 has a recovered contact release threshold role. This is not by itself evidence for fragment spawning or mesh destruction. Cone value0 bypasses this setter; glass150 and chain-link1 are distinct physical configurations requiring further effect/state validation. Raw solver and contact snippets are also retained in release-solver.asm and release-contact.asm.

## Source trigger registration and swept geometric admission

Exports672840 and667e70 show the streamed source obtains its collision-centered transform and halfextents, then builds a trigger carrying flags OR0x40143.667e70 synthesizes a one-command resource using keyEB626F77, payload fields source identity, position, quaternion and activation byte. This resource leads to63b940 and the already-recovered63b790 factory promotion.

781840 enumerates spatial candidates, checks enabled/mode flags and per-tick duplication, and calls7669f0 before7817b0 dispatch.7669f0 expands broadphase reach by speed*dt, computes predicted position, and selects sphere/cylinder/OBB geometry tests (OBB48b5a0/48c100). No per-archetype damage/impulse threshold is read in this promotion path. This geometric activation mechanism must not be conflated with the later layout+18 contact release threshold.
