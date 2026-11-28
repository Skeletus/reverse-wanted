# Non-barrel blocker follow-up

Original installation remained read-only. All native exports identify speed.exe SHA-256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. This is static executable/resource evidence, not a recording of original gameplay.

## Zero-controller movable profiles: promotion branch resolved

Fresh explicit-seed Ghidra 12.1.4 exports are retained in `native-no-controller/exports/` and `native-no-controller-2/exports/`.

- Existing `67bc20` constructs the ordinary scenery source and calls `6778f0` for an unhidden registration.
- `6778f0` at `677970` invokes source interface owner+e4 virtual+4. Original vtable `8a9d90` binds that method to `66b520`. At `677973..677980`, a true result immediately creates/updates the promotion trigger through `672840`.
- `66b520` obtains the collision model through source interface virtual+40. Its only failure is a null collision model; otherwise it computes the collision-centered transform and returns true. It does not test any sequence/controller key.
- `672840` creates the already-recovered `667e70` geometric promotion trigger, with the original half extents. The later `63b790` event path creates the Smackable through its verified source collision/attribute interfaces.
- The later optional sequence-start branch at `677a10..677a1f` passes `layout+8` into `6e9f20`. `6e9f20` at `6e9f2a..6e9f30` explicitly returns when that key is zero. This is a no-sequence branch, not a failure to create physical promotion.
- Earlier reset methods are not hidden rejection gates: `6725f0` stores the two passed owner-reference words; `6fc820` clears child components; `6f26f0` clears a controller list. Neither requires a nonzero sequence.

Therefore the previous generic admission gate was too restrictive for a fully zero 20-byte controller header. It now accepts either the already verified cone/generic header or an entirely zero header. All existing release-zero, response-Boolean, lifecycle-tail, full-body/spec, mass/inertia, collision shape, transform and visibility constraints remain in place. Unknown nonzero controller headers remain unsupported. This does not add destruction or effects for zero-controller objects.

Expected additional supported registrations from the retained raw census:

| Attribute | Collision | Original model | Count |
|---|---|---|---:|
| `5837d3b1` | `faa4b4af` | `XO_LoungeChair_1b_00` | 12 |
| `7d4f2a2e` | `aa672d07` | `XO_Shovel_1b_MK_00` | 15 |
| `89b6d9fa` | `deb5a220` | `XO_FlatTire_1b_LR_00` | 1 |
| `8f0cdbdc` | `08fa626d` | `XO_SubwayGarbageA_1b_00` | 2 |
| `c6cecf83` | `25496dc0` | `XO_LawnChairA_1b_CK_00` | 48 |

These 78 placements have original mass100, release0 and response/lifecycle bytes `[1,1,0,0]`. The `89b6d9fa/761d32e0` tire-pile pair has 141 registrations but a different compound collision resource; it is not admitted by this change. `no-controller-resources.json` retains all six pairs, including this unsupported sibling.

## Missing fence collision resources: wider negative search

The two unresolved keys remain unresolved; no geometry is fabricated.

- `bab2fd8b`: two registrations in disk649, record offsets238858320 and238858384; attribute `ddea5fea`.
- `1c194c84`: three registrations in disk750, offsets256492912,256492976,256493040; attribute `60009ce5`.

`fence-key-search.json` covers 806 installed `.bin/.bun/.lzc/.vlt/.exe` files (1,182,883,124 bytes), searched read-only for exact little-endian key bytes. Its ten hits are exactly two words (+20,+24) in each of the five known registrations. There is no additional key occurrence in those carriers.

`fence-extra-key-search.json` adds42 installed `.big/.tpk/.dat/.dyn/.csi/.evt/.mxb/.idx/.db/.asi/.dll/.256` files (334,003,184 bytes), with zero occurrences. Raw compressed archive scans are not equivalent to decoding their members.

`fence-compressed-search.json` separately decodes all four whole-file JDLZ `.lzc` carriers: FrontB6,677,024 bytes, gameplay2,105,216, GlobalB2,803,648 and InGameB946,264. None contains either key. Full decoded SHA-256 values and consumed lengths are retained. This closes the specific whole-file JDLZ omission, not every possible embedded/compressed/generated resource source.

Fresh `681340` confirms exact registry lookup across registered resource tables, with no fallback alias or approximate-key branch. `681540` rejects a missing/empty collision resource before source creation. Existing `681620` then sets the associated scenery handle hidden flag0x10 when source creation returnsnull. This explains the native handling *if* these registrations also lack their resources at runtime; static absence in the searched files does not establish that runtime condition universally. The reconstruction continues to retain their metadata/visuals as requested and marks collision unsupported.

Further work requires a genuine resource definition, a proven loader that synthesizes these keys, or runtime registry evidence. Substituting a similarly named fence collider is not supported by the evidence.

## Validation

The narrow Rust gate and installed total assertion were updated. Fresh installed test/export results are recorded alongside this report; no matched original-game trajectories were produced. All remaining native friction, damping, sleep and world-contact limitations of the generic solver still apply.

Fresh validation completed successfully: `cargo test -p rockport-assets --lib -- --include-ignored` passed22 tests, zero failed/ignored, including both original props installed tests, water emitter/texture contracts, and barrel resources. The follow-up `m63_props` export exited0 and contains2,006 supported placements. `no-controller-runtime-counts.json` verifies exactly78 additions across the five listed pairs; the compound tire pile remains excluded. Final parent validation covers subsequent shared-runtime changes.
