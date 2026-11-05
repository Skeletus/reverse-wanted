# Original particle/effect mapping

Current implementation loads the original glasstrail1 group and installed glass, smoke and spark textures, runs a bounded particle adapter, and submits original billboard/UV/material data through the existing renderer. Source actions obey immediate-child lookup; particle requests arise from qualifying fragment IMPACT_1 events, not an invented source burst. See PARTICLE-NATIVE.md for the recovered consumers and FIDELITY-GAPS.md for the remaining host timing, numerical, alpha-test and comparison limits. Full original-game parity is not claimed.

## Script dispatch

Installed L2RA chunk3b811 at0x10d400 contains `glasswindow_seq` (CARP base0x10d420). Script action c1af4fdd is named **EPlayObjectEffect** by native literal8a71b0. Dispatch index111: constructor62f610/623c40, serializer623cc0, parser62f690, vtable8a71a8 event640ed0 →63aa10. Its action names include `sfx_glass_shatter`, `glasstrail1`, `dustfall_lg1`, `hitdust1`. ESpawnFragment2554c48a is a separate action; sound, particles and model fragments must not be conflated.

Native63aa10 hashes the name through454640, resolves Effects classEBCEE74C via455fd0, and requires object ID+20. It resolves world object through930514/5d51f0, evaluates object virtual+24 unless action flag+1c bypasses that gate, and obtains object/node transforms. Generic dispatch6f4430 packages Effects and transforms into World_OneShotEffect (vtable8b0400). Its virtual6e85f0 hashes literal8b0418 through5cc240; registration88d6f0 uses the same literal and installs callback786c40 in registry988ebc. The argument998c21c0 is context, **not** the message hash. Some paths use object virtual+74. Bounded exports `audio/exports5/` retain actual assembly; decompiler parameters are incomplete and should not replace the register/stack contract.

## Asset reference chain

| Script name | Effects hash | ABA86E60 group | Group's B30B18AF entries |
|---|---|---|---|
| glasstrail1 |ED9DBD4D|B14A8CF9|969AC15A,746D82D5,F4C0DDC9,2C6FC730|
| dustfall_lg1 |F99C8D72|C3C0FA78|FEC18404,D3DEB628,F20A9C86|
| hitdust1 |82492B58|A6D64AC8|746D82D5|

Group dense offsets in extracted attribute data are60736,57064,55976 respectively. Their first array header is u16 capacity6, u16 count4/3/1, u16 stride12; entries are class/node references. Do not confuse capacity and count. Effects sparse fieldABA86E60 provides the group reference; optional0099cb26 scale is1 for glasstrail1/hitdust1. Native getter738880 returns classABA86E60. The candidate name `emittergroup` hashes to that value but a matching executable class-name literal/consumer contract remains unconfirmed; B30B18AF semantic class name is unresolved.

`sfx_glass_shatter` has a separately verified original sound mapping to descriptor111..113 (see AUDIO.md). Its name prefix alone did not establish that result. Additional effect fields a311c644/09925106 are unresolved and must not be silently ignored when claiming full original behavior.

## Historical mapping-only gate (superseded)

The first investigation stopped at group references. Subsequent bounded native work closed the selected glasstrail1 consumers and installed texture joins; see PARTICLE-NATIVE.md and the particle modules. This paragraph records the earlier evidence gate, not a present claim that playback or decoding is absent. Raw references alone still do not admit other groups such as dustfall_lg1.

## Recovered dispatch and limits

Callback786c40 evaluates separate optional polynomial coefficients a9402c33 (particle strength) and15e6552f (audio strength) on incoming vector magnitude. Native768980 evaluates Horner cubic and clamps0..1. Assembly786dc0..786e43 proves default coefficients[0,1,0,0], a linear magnitude response. Do not use the decompiler local-variable ordering to infer coefficients. The callback also applies separate distance/filter fields98dba438 and1a2f2b1b, object velocity scale0099cb26, body flags and transforms. Particle branch resolvesABA86E60 and calls50c7b0; audio branch calls779430.

Allocator50c7b0 verifies all referenced entries before creating a group via50c650. Recovered capacity checks are fewer than501 referenced emitters and fewer than200 groups, with flag-dependent reclamation of existing groups. These are original shared manager limits, not justification for a new per-prop fragment count. Emitter initialization, update/render fields and lifetime semantics were subsequently recovered for the declared group in PARTICLE-NATIVE.md. Evidence for this earlier dispatch stage: audio/exports6 and exports7.

## Action marker admission (critical)

Raw EPlay action word2 becomes runtime+0x0c marker. For non-null marker,63ab42 obtains the collision wrapper,620c60 delegates to66a6a0, and66a6a0 scans the immediate child range in stored order. It returns the **first** child whose+0x28 marker matches, without iterating all matches. A missing collision wrapper or marker exits the action at63acd4. Raw word5 (runtime+0x18) affects coordinate conversion in the attachment branch only; it cannot bypass the missing-marker guard. Therefore four equal732ca00f markers do not imply four effect dispatches, and absent markers do not fall back to the impact point.

Raw word3 becomes runtime+0x10 scalar, clamped0..1 by401d70. Instructions63aae4..63ab2d initialize an effect vector[0,clamped_scalar,0]; marker orientation can rotate it. Scripted SFX with marker0/scalar1 therefore has vector magnitude1, not the BMW contact velocity. Use that original action scalar through the effect strength curve. Evidence: exports5/0x63aa10.txt, effect-constructor-fields.asm, effect-marker-wrapper.asm, effect-marker-first-match.asm.

## Source versus fragment action ownership

Storefront root has child_link1/count7; its direct children are records1..7. Markers732ca00f at8..11 are nested under fragment parts2..5 and are outside the source root's immediate lookup range. Source particle actions therefore cannot use those nested markers by flattening the resource. This does not imply the whole storefront produces no particles.

Original glass_frag profile names a82f4fcb glasswindow_frag_seq (L2RA chunk1101792). Its Default transitions are **IMPACT_1=4867478b** and EXPLOSION=ab556d39, not OBJECT_COLLISION (d59062c8 names the enclosing state container). Four start-bound glasstrail1 actions reference5f448428,5c454756,732ca00f,30ea62fc with scalar1, then three fragment actions. Its3.0-second action duration is not an emission delay. A fragment's own collision part can resolve its own nested732ca00f child. The native IMPACT_1 admission condition and fragment sequence ownership must be integrated before claiming full effect behavior.

`prop_effect_dispatch.rs` implements original immediate-child lookup, first-match, missing-marker no-op, scalar and eligibility guard in engine world axes. resolve_script_effect_from_part accepts the fragment collision-root index; the source wrapper uses index0. Nonzero attachment keys remain explicitly unsupported. Later emitter initialization/update/render evidence is tracked separately in PARTICLE-NATIVE.md; this document's earlier decoder gaps describe the mapping investigation, not a replacement for that later evidence.

## Fragment impact sequence implementation

`fragment_effects.rs` decodes the installed a82f4fcb fragment state/action tables and validates the supported seven-command program. Native6772c0 is the IMPACT_1 notification consumer: a registered original sequence and contact-point speed strictly above1m/s are necessary. Event kinds1/2/3 with positive scale select the first impact event. The engine bridge uses positive actual world normal impulse or positive BMW-to-prop impulse plus the pre-solver relative contact-point speed. This is an explicit adapter from the existing host contact solver: a swept speculative contact with no applied impulse does not qualify; a positive speculative impulse may notify before the original engine's contact time. No velocity threshold or impulse is added to vehicle physics.

Each fragment owns Default/Active/Damaged state. The first qualifying notification runs the four original EPlay requests immediately, resolves markers against that fragment's immediate children, and queues only successful resolutions. Repeated contacts in Active or Damaged emit nothing. The original3.0-second action duration is360 fixed ticks; it changes sequence state and does not delete debris. The three original secondary fragment requests have no matching local child markers in the six supported fragment instances and are verified no-ops; changed assets with those markers are rejected as unsupported. No landing sound is invented.

Parts2/3/4/5 each resolve one732ca00f marker and can request glasstrail1. The other two supported fragment parts resolve none. The root storefront still resolves none of its nonzero particle markers. Renderer requests carry the fragment collision-root index, original marker/action words, source body transform, resolved effect pose/vector and original world or BMW contact telemetry. Contact variants remain distinct; a world contact is not synthesized into a BMW event. Resources are immutable, pose values are copied, and state is destroyed with the session-owned fragment.

Validation added: strict speed/positive-impulse boundaries; one notification only through completion; installed program and four actual marker owners; source marker rejection; actual runtime world/BMW report bridge yielding four requests and zero duplicate requests. See final parent test logs for execution results.
