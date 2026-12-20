# M6.3 street furniture

The installed Rockport world gained **792 interactive placements across 61 models and 210 sectors**. The baseline came from running the same loader before editing. All 12,562 previously playable registrations remain present. The current 13,354 bodies comprise 12,872 original registrations and 482 host additions. Bodies are resident only while their sector is active.

| Screenshot family | Newly playable | Playable after this change | Impact behavior |
|---|---:|---:|---|
| Park benches A and B | 52 | 427 | Four or five pieces, wood sound and marker-dependent dust |
| Bus shelters B and D | 86 | 135 | Six or five pieces, with separate glass panel effects on B |
| Phone B and PhoneBooth C | 66 | 165 | Enclosed booth detaches into six pieces. The existing payphone releases coins |
| Speaker boxes | 15 | 15 | Release and tumble as one piece |

The [model totals](models.csv) and [placement ledger](placements.csv) include furniture, waste containers, bike racks, bikes, signs, lights and other supported objects. Coordinates are scene origins in renderer axes. A blank registration offset marks a host addition. The [sector census](sectors.csv) covers every streamed sector. The [remaining pairs](remaining-pairs.csv) list the 612 physical registrations outside the ordinary prop runtime, including special structures, parked vehicles and pursuit assets. Some have separate gameplay systems. The [other visual copies](other-visuals.csv) list unregistered placements of models that have native registrations elsewhere. The audit leaves these as scenery because visual similarity alone cannot establish the intended behavior of every placement.

## Evidence

REA opened the installed x86 speed.exe with Ghidra 12.2. SHA-256 was `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. REA decompilation of 681620 showed the scenery handle lookup through 723c90. The 620c60 wrapper calls 66a6a0. A separate headless Ghidra pass with tools/M5Focused.java confirmed the following paths.

* 66a6a0 walks the immediate collision children using a 48-byte stride and marker at +0x28. 677540 resolves the hierarchy part through 66b020 before looking up its collision marker. Missing markers prevent the two phone explosion actions from firing.
* 684df0 reads the release field at +0x18 during body promotion. 6772c0 derives the impact tier from point velocity. The existing M6.3 contact adapter supplies solved impacts and the pin release test. No extra impulse was added.

| L2RA controller | Controller offset | Solid | Attribute | Collision and offset | Native contact data |
|---|---:|---|---|---|---|
| busstopsmack 1fee2f7e | 1060672 | 157f7079 | 1fee2f7e | b5e8e9b5 at 1262080 | 22 records, 100 kg, impact trigger |
| ph_booth_seq 87c94184 | 1122176 | c434de72 | a98d0cb7 | 8a06adbc at 1243520 | 12 records, 500 kg, release momentum 20,000 |
| bench d7115df4 | 1058048 | 9f8ce645 | d7115df4 | cc1d9870 at 1236192 | 7 records, 100 kg, impact trigger |

Both new structures use the original intact collision root and child contact channels after separation. Both disable vehicle feedback. The shelter resolves four hitdust1 markers. Three panels run glassshatter1 (c8873d22 at 1100992) on secondary contact. The booth resolves glasstrail1 and wooddust1. The original single-band audio nodes a04ec9f4 and ef1ffa1a select break variants 114–116 and coin variants 97–104 through the existing spatial mixer. Damage uses authored rigid pieces. No continuous mesh bending was identified or added.

## Coverage and limits

Of the 310 restored registrations, 147 use the newly bound controllers and 163 use a rigid pose recovered from scaled scenery. When the native promotion is non-rigid, a polar decomposition preserves the drawn center and strips stretch from solver orientation. Contact dimensions remain those of the physical resource. The 482 additions use exact model names and solid keys from registered copies at placements without a native registration. Their behavior is inferred. All additions share the existing streaming, contact, destruction and reset paths.

The [automated driving results](validation.txt) exercise the reconstructed BMW driver with installed assets. The catalog test drives the 211 direct targets for 840 ticks each. The other two models are suspended cables triggered by pole events. The world test checks publication, reset and eviction across 605 sectors. The 720 archive directory entries include non-streaming sections. The CPU scene pass found a tagged draw for every admitted body, with no sector load failures. All 256 scaled bodies registered a hit against BMW collision primitives. The road test uses diagnostic spawn poses and initial speeds. It verifies contact and finite motion, with a 10 km/h margin for unexpected speed gain. The two booth approaches have different locations and contact normals. Road speed alone does not determine release.

These are automated gameplay and CPU mesh checks. They do not measure original-client parity, audible mix quality or frame-rate impact.

## Reproduction

Set NFS_MW_ROOT to the installation folder. Run from the repository root with a fresh render output directory.

```powershell
cargo run --offline -p rockport-assets --example m63_props -- "$env:NFS_MW_ROOT" > target/props.csv
cargo test --offline -p rockport-assets --lib -- original_prop_draws original_catalog_census --ignored
cargo test --offline -p rockport-runtime --lib --test m63_original_props --test m63_catalog_lane -- street_ every_scaled_registration every_admitted every_playable drive_and_restore wood_impact_sound --ignored --nocapture
New-Item -ItemType Directory target/prop-audit
cargo run --offline -p rockport-runtime --example m63_render_audit -- target/prop-audit
```
