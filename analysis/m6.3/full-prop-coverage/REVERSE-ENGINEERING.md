# Original prop reconstruction evidence

The installed `speed.exe` SHA-256 is
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
REA opened it with the Ghidra provider and confirmed this identity in this pass.
REA's `analyze_function(0x681620)` request timed out after 300 seconds;
it produced no usable new function evidence. The REA session was closed.
This is a tooling limitation, not evidence that the loading path is absent.

`python tools/run_m63_full_prop_ghidra.py` runs Ghidra 12.1.4 with explicit
seeds and no default auto-analysis in a disposable workspace project. Its
exports retain executable identity, assembly, pseudocode and bounded references.
It reads the installed executable without changing it. Broad or indirect callers
outside these seeds remain unknown; decompiler signatures are not original source.

## Contracts reused and independently checked

| Evidence | Meaning | Limit |
|---|---|---|
| `681620`, `66b690` | Registration attribute +28 resolves in smackable class CE70D7DB | A matching name is not an admission rule |
| `681540`, `681340` | Registration collision +24 resolves the original resource | Multiple child models need their own behavior |
| `723c90`, `67bc20` | Handle +2c joins six-byte 34108 rows to scene and placement | Preserve disk owner and exact placement index |
| `66b730` | Selects first nonzero scenery model solid key | LOD/material completeness is a separate issue |
| `688660` | Native mass, cuboid inertia, positive multipliers and backend selection | Shared integration does not establish shared effects |
| `684df0`, `697020`, `6982a0`, `488f70` | Fixed-contact pin and strict approaching-momentum release | Release is not automatically fracture |
| `697050` | Detached event dispatch after release | Must resolve the actual source sequence |
| `67bf80`, `6828d0` | Sector hidden-bit retention and 180-clock-unit expiry | Arbitrary body poses/velocities are not retained |

Detailed existing assembly-backed evidence is in
[native-owner/FINDINGS.md](../native-owner/FINDINGS.md),
[attributes/README.md](../attributes/README.md), and
[destruction-effects/ORIGINAL-ROUTINES.md](../destruction-effects/ORIGINAL-ROUTINES.md).
Fresh inventory source hashes and record offsets are retained in `raw/` and
`ORIGINAL-INVENTORY.json`. Historical reports can describe earlier support;
the current executable export and coverage report determine this pass's support.

## Scope and taxonomy

Scenery identities, physical registration pairs, attribute collections and runtime
profiles are distinct inventories. No single count can substitute for the others.
Names are search hints only. Unregistered scenery is not automatically a static
obstacle; registrations are not automatically ordinary props rather than scripted
structures. Vehicle-looking scenery is not live traffic simulation.

No synchronized original-game impact recordings were produced. CPU resource
decoding, deterministic reconstruction impacts and native assembly provide
different forms of evidence; none alone establishes exact original-game parity.

## Barrel and no-controller follow-up

Fresh bounded exports and reused matching-hash evidence close the exact barrel source fallback, per-fragment collision channels/terrain probes, hierarchy-first no-op guards, source-hide acknowledgment and zero-sequence promotion branch. See BARREL-COLLISION.md, BARREL-SEQUENCE-EVIDENCE.md and followup/NON-BARREL-BLOCKERS.md. The water Effects/group/emitter/texture joins and acceleration consumer are retained in followup/WATER-PARTICLES.md. With the separately verified tire-pile compound profile, these observations enabled 2,147 admitted placements; they do not establish complete native simulation fidelity. BARREL-AUDIO.md retains the additional severity, material, registry and bank evidence.
