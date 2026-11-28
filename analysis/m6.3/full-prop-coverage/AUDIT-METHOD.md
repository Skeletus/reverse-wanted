# Reproducing the inventory and coverage join

`tools/m63_full_prop_coverage.py` opens original files read-only. Its output directory must be outside the installation. It hashes every source of the bounded resource scan and refuses to join stale source evidence. Runtime support must match an exact original registration offset, owner, collision key and attribute key; duplicate or unmatched support entries are errors.

To rerun discovery into a **new** output directory:

```powershell
python tools/m63_full_prop_coverage.py --refresh --game-root 'D:\NFS MW\Need for Speed Most Wanted 2005' --output-dir analysis/m6.3/full-prop-coverage-new
```

The census intentionally refuses to overwrite previous raw evidence. To update coverage after a new runtime export, run without `--refresh` against its existing output directory:

```powershell
python tools/m63_full_prop_coverage.py --runtime-support analysis/m6.3/full-prop-coverage/generic-runtime-props.csv
python tools/m63_full_prop_coverage.py --verify
python tools/test_m63_full_prop_coverage.py
```

Supply `runtime-support.csv` from the `rockport-assets` `m63_props` example. Supply `render-ready.csv` from the runtime render audit when available. Their absence means unknown coverage, never proof of unsupported original behavior. `render_ready` means CPU scene assembly; it cannot establish GPU visibility, matching appearance, or validated placement. The runtime support export establishes admitted collider/physics profiles; it does not establish original-game parity.

`--runtime-support` selects an explicit export instead of the default. The resulting reports retain its SHA-256 and path. `--verify` independently reloads the deliverables and checks referential integrity without regenerating them. `REGISTERED-RESOURCE-GAPS.md` enumerates every registered attribute/collision pair, admitted count, and resource-specific implementation blockers; unresolved gates remain explicitly labeled.

`ORIGINAL-INVENTORY.json` includes every discovered scenery identity, even unplaced identities, and all registered attribute/collision pairs. The identity uses original model name bytes, four solid keys and model tail words +3c/+40/+44. These 17,126 visual identities are **not** 17,126 verified ordinary environmental prop classes. They also include roads, terrain, buildings and potentially scripted objects. Name substring matches do not filter the inventory or confer physics.

`PLACEMENT-COVERAGE.json` preserves all 77,783 original scenery transforms and 13,484 original object registrations, with exact handle-table joins. Registrations reference existing placements; the two populations must not be added together. Each original matrix retains its signed i16 components and 1/8192 scale. No placement is synthesized from a model name or a collision bounding box.

Both machine-readable reports preserve null for unproven behavior. A missing physical implementation is not converted into generic solid collision or an assertion that the original is visual-only. No coverage subsystem inherits success from another. `COVERAGE-SUMMARY.json` and `COVERAGE-REPORT.md` show both all-scenery and native-registration denominators, neither of which is a verified ordinary-prop taxonomy denominator.

The fresh resource scan covers global L2RA, all 720 STREAML2RA directory entries and GLOBAL `.bin`/`.bun` files. Six regions reject generic chunk framing; the VPAK decoder independently recovers `attributes.bin`. Other non-chunk formats, compressed dependencies and the relevance of other installation directories remain unresolved. The 3,090-file installation roster explicitly distinguishes scanned sources from files whose relevance has not been established. This prevents a bounded scan from masquerading as exhaustive original content recovery.

Known unresolved collision keys are `0x1c194c84` and `0xbab2fd8b`; original registrations and their exact scenery identities remain in the reports. All 97 registered attribute keys resolve to decoded attribute records, but decoded raw fields do not by themselves establish their simulation semantics.

Validation performed for this audit: fresh installed scenery/collision/attribute decoding; source SHA-256 verification; unique archetype and placement identities; archetype placement-count reconciliation; exact support resource identity checks; complete registration-to-scenery join accounting; Python syntax checks. This is structural evidence, not original-game fidelity testing.
