# Full original prop coverage expansion

The current catalog, driving validation and remaining work are summarized in [M6.3 status](M6.3-STATUS.md).

Status: implemented discovery, resource accounting, full metadata gallery and
additional evidence-gated movables. **The comprehensive original-fidelity
milestone is not complete.** Unsupported content remains visible and accounted
for; it does not acquire invented collision or destruction behavior.

Original installation is read-only. Existing uncommitted editor, Testing Grounds,
recovery and runtime work was retained. Changes stay on `feature/rockport-engine`.

## Original inventory and first admission pass

The admission totals below describe the initial expansion. The current per-model totals and validation results are in [M6.3 status](M6.3-STATUS.md).

| Inventory | Count |
|---|---:|
| Scenery resource identities, including unclassified/non-prop scenery | 17,126 |
| Original scenery placements | 77,783 |
| Original physical registrations with exact placement joins | 13,484 |
| Registered attribute/collision pairs | 265 |
| Distinct registered attribute keys | 97 |
| Relocated smackable collections, including bases/fragments | 181 |
| Bounded collision resources / distinct keys | 488 / 461 |
| CPU render-ready placements / all scenery placements | 66,410 / 77,783 (85.38%) |
| CPU render-ready registered placements | 13,484 / 13,484 (100%) |
| Admitted physical placements / registrations | 2,147 / 13,484 (15.92%) |
| Admitted physical pairs / registered pairs | 43 / 265 (16.23%) |

These are explicit discovery boundaries, not a claim that every scenery model or
smackable collection is an ordinary environmental prop. The final original prop
taxonomy and every alternate placement system are still unresolved. Rendering
coverage means CPU geometry/material submission was constructed, not original
shader parity or a screenshot of every placement. Unsubmitted rows remain unknown,
including view/event/shadow restrictions; they are not automatically missing assets.

The runtime now admits **1,446 additional generic movable placements across 38 resource
pairs**, plus **415 water/crash barrels across two pairs**: supported pylons, chairs, crates/spools/crushed boxes, sandwich boards,
portable toilets, squeegee stands, stationary scenery golf-cart objects and
cardboard boxes, vending machines, dumpsters/bins, bridge gates and planter palms.
Admission uses original resource contracts, never these names. The additional
78 no-sequence placements use the independently verified no-controller promotion
branch; see `followup/NON-BARREL-BLOCKERS.md`. Another 141 original tire piles now
use four mask-filtered child boxes and 32 decoded terrain probes; their compound
collider is not replaced by the root bounds. See `followup/TIRE-PILE-ADMISSION.md`.
The accepted **284 cone/pylon placements** and **two storefront placements** remain.
The original response flags preserve vehicle-unaffected profiles; 243 new
vending-machine/dumpster placements instead use verified two-way response.
No traffic, police, races or scripted Pursuit Breaker gameplay was added.

Storefront retains one supported destruction pair at two placements, with original
six-fragment geometry, mapped shatter audio and partial original fragment particles.
Barrels now execute their original detach sequence, bind the two CrashBarrel
fragments, honor WaterBarrel missing-part no-ops, and emit the four original water
particle profiles. BMW-to-barrel material impact audio and the separate original release sound are implemented; world/fragment material audio remains incomplete.
The eligible destruction/audio/particle denominators are unknown, so their full
coverage percentage is not asserted. `COVERAGE-SUMMARY.json` distinguishes known
implementation from end-to-end validation and records all denominators.

## Reproduce and inspect

From the repository root, set `NFS_MW_ROOT` to the installed game directory.
The retained fresh census is under `raw/`; see `AUDIT-METHOD.md` for regeneration.

```powershell
$env:NFS_MW_ROOT = 'D:\NFS MW\Need for Speed Most Wanted 2005'
python tools/m63_full_prop_coverage.py --runtime-support analysis/m6.3/full-prop-coverage/followup/runtime-support-with-tire-piles.csv
python tools/m63_full_prop_coverage.py --verify
cargo run -p rockport-editor -- --game-root "$env:NFS_MW_ROOT"
```

Select **Prop Testing Grounds** in the editor scene selector. Search all 17,126
metadata identities with 48-row pages. Select an entry and **Load preview / set
impact target**. Only the selected resource is decoded; starter gallery and lane
population remain bounded. Unsupported previews display diagnostics. See
`TESTING-GROUNDS.md` for reset, impacts, export and resource limitations.

## Water-filled barrels

Exact original names are `XO_WaterBarrelA_1b_00` (10 placements) and
`XO_CrashBarrelA_1b_00` (405 placements), attribute `66e51513`.
Their original mass is 700 and contact-release scalar is 10000. Their compound
collision and eight-action `wtr_barrel_seq` are not the cone profile.

In Testing Grounds search **WaterBarrel** or **CrashBarrel**, then load the target.
Original intact bounds collision, pin/release, detach sequence, CrashBarrel
lid/body fragments and water particles are implemented on the host solver.
WaterBarrel has no hierarchy-bound fragments; its native guarded part actions
are no-ops and its released source remains visible. BMW contact and release sounds use their original bank mappings. World/fragment
audio and matched original-game parity remain incomplete. Test low-speed pinned contacts separately
from faster releases: release uses strict normal approaching momentum >10000,
not a universal speed threshold or the final solver impulse. Search **YellowBarrier** separately; a name/color match does not establish
that it is the same physical archetype.

In Rockport, use **Go to sector 2048** and inspect original renderer coordinates
`[469.98856, 125.52541, -637.81818]`, scene 2008, placement 31, solid `193de0f2`.
Other WaterBarrel placements occur in sectors 944, 962 and 1053. These are object
coordinates, not tested BMW spawn poses. Use the existing editor camera/spawn
tools to approach the object on its actual road surface; do not duplicate it with
an authored prop. For CrashBarrel, inspect sector 154, scene 114, placement 19, renderer coordinates
`[2163.984863,142.300278,-2409.276855]`. Reset the BMW and target in Testing Grounds
or start a new Play session to restore the intact source. These reconstructed
behaviors still require matched original-game measurement.

## Evidence and remaining work

- `ORIGINAL-INVENTORY.json`: all scenery identities, registered pairs, attributes,
  collision resources, original references, status and confidence.
- `PLACEMENT-COVERAGE.json`: transforms, streaming owners, joins and subsystem status.
- `REGISTERED-RESOURCE-GAPS.md`: every registered pair, admitted count and blockers.
- `PROP-CLASSIFICATION.md`, `PHYSICS.md`: original fields and safe simulation gates.
- `REVERSE-ENGINEERING.md`, `DESTRUCTION-EFFECTS.md`: native contracts and action dependencies.
- `VALIDATION.md`, `FIDELITY-GAPS.md`: executed checks and unresolved acceptance criteria.

Do not interpret this work as exact original parity. Matched original-game impact,
audiovisual, streaming and reset measurements remain required.
