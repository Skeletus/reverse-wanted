# Tire-pile pair: independently recoverable compound movable

Scope is only original attribute `89b6d9fa` / collision `761d32e0`, model `XO_TirePileA_1b_00` (141 exact registrations). The initial investigation below led to the implemented admission described at the end. Findings reuse the same matching-speed.exe native consumers already recovered for barrel collision selection; there is no new native runtime recording.

## Resource and selection

`TRACKS/L2RA.BUN` chunk3b901 starts at1237568, payload length1000; aligned resource header1237584 names761d32e0 with eight48-byte records. The source root has marker0, flags40, child link1/count7, identity quaternion, zero translation, native half extents `[.489,.515,.362]` and local center `[0,.515,.181]`.

Native672050 enumerates the immediate child range;66a890 rejects child flag20 and only then registers primitive channels/extra geometry. Applying those existing rules:

| Records | Flags | Action |
|---|---|---|
| 1,4 | 6e | Excluded in CHILD mode by20, despite lower channel bits; do not create extra solid boxes |
| 2,3,5,6 | 56 | Four admitted ordinary boxes; world2 and dynamic4 channels, plus10 point-list data |
| 7 | 60 | Excluded effect marker e94f3264 |

Each admitted child has no children, no sphere flag1, positive dimensions, quaternion `[23169,0,0,23169]/32767` and an original local translation. Therefore no unresolved primitive type remains for this pair. Unlike intact barrels, at least one child succeeds; the source root bounds fallback must NOT replace these four colliders.

The exact record values and source offsets are in `tire-pile-collision.json`. Tail offset follows the eight records and contains four point lists, each eight float4 points, consuming all592 remaining bytes exactly. Active child indices2/3/5/6 select lists0/1/2/3 via byte17. Native66a730/66a890/697120/696b40 establish the same body-relative terrain-point registration as the barrel fragments; do not apply child rotation/translation to these points again. Total32 probes is below the current64-probe host cap. Four world and four dynamic child boxes are below the current32-shape caps.

## Physical profile

Attribute89b6d9fa is the already-admitted no-controller tire profile used by the single flat-tire placement. Its first20 dense bytes are zero, mass100, release0 and response/lifecycle bytes `[1,1,0,0]`. The source zero-sequence promotion proof in NON-BARREL-BLOCKERS.md applies directly. It needs no barrel destruction sequence, fragments or water effect. Original effect references remain references until their separate consumers are implemented.

Safe admission can reuse the existing generic candidate's inherited full-body, gravity, contact coefficient, mass/inertia and response checks; compute cuboid inertia from the source root bounds as native688660 does. In addition, retain the barrel compound-path validation for original rigidbodyspecs zero shape padding and byteff=0 (terrain point path). Do not accept arbitrary compound profiles simply because their model name contains tire.

## Placement screening

`tire-pile-placement-screen.json` checks all141 exact handle joins: no hidden0x10 flags, no nonunit/sheared scenery matrices under current0.001 tolerances, maximum native quaternion norm-squared error0.000061666, and maximum source/scenery position error0.000244171. Production admission must still perform its normal exact quaternion agreement, view and streaming ownership checks; this static screening is not a successful runtime export.

## Proposed bounded implementation

Add a source compound-shape resource attached to OriginalProp independently of destruction/barrel metadata. For this exact pair, use root index0 to select the four immediate boxes and32 ground points, retaining separate world/dynamic masks. Initialize body center from the original root center and body half/inertia from root dimensions; populate DynamicBody contact_shapes/world_shapes/ground_probes using the existing native-to-render conversion. Do not set pin or sequence state. Preserve source mesh ownership and the existing generic visual transform/reset path.

The existing solver can express all observed shapes/channels for this pair; remaining work is integration and installed original-transform/impact/reset testing, not a newly unknown binary format. General host solver/terrain/sleep/native-timing limits still apply. Expected upper bound is141 new placements, with the fresh production export determining the actual admitted count.

## Implemented asset admission

The bounded source compound contract is now implemented in `rockport-assets/src/props.rs`. `OriginalProp.compound` carries four original `BarrelCollisionBox` records and32 body-relative terrain points independently of barrel/destruction metadata. The exact761d32e0/89b6d9fa pair is the only new compound source admission. Unknown attribute associations with this collider remain diagnostic-only. Original generic transform/scale/visibility checks still run.

Shared immediate-child and terrain-list readers now take an explicit root index internally. Existing barrel APIs retain their nonzero-marker and unique-marker gates; the tire source selects index0 only after validating its exact topology. Installed mutation tests reject an excluded-part flag becoming active, incorrect terrain-list indices and truncated tail data. The full installed census test now separately asserts141 compound sources,1,446 generic movables and2,147 total supported placements; its fresh result is retained in `tire-pile-assets-tests.log`.

Fresh installed asset validation passed: `cargo test -p rockport-assets --lib -- --include-ignored` completed23 passed,0 failed,0 ignored, including the new tire-pile mutations and all141 production loader admissions. The supported total is2,147 placements, with1,446 generic movables. `runtime-support-with-tire-piles.csv` is the follow-up executable export; parent integration checks cover actual BMW contacts, terrain behavior, reset and rendering.
