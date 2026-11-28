# Rockport roadside breakables

The installed PC executable has SHA-256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. REA identified the executable. Ghidra seed disassembly is under `native/exports`, `consumers/exports` and `physics/exports`. Addresses below are preferred image virtual addresses. The CSV joins `../full-prop-coverage/ORIGINAL-INVENTORY.json` to `MODEL-ACTION-BINDINGS.json` by complete scenery identity. Its action column records passing marker prerequisites and actions with separate native event consumers. Runtime validation is a separate measurement.

| Registered family | Attribute | Models | Placements | Mass | Contact release | Sequence |
|---|---|---:|---:|---:|---:|---|
| Campus trees | d94f8a1d | 2 | 417 | 100 | 10000 | 81510c36 |
| Forest smack bush | 084d25c6 | 1 | 649 | 100 | 1 | c817fadc |
| Street, park and court lights | 48527f4e | 8 | 426 | 200 | 7500 | 47acb450 |
| Street and traffic poles | 2fa42b88 | 8 | 1022 | 200 | 7500 | 47acb450 |
| Cable-mounted lights | 66ab94c3 | 2 | 339 | 100 | 0 | 8baf9651 |
| Traffic signal cables | 4c83e0a3 | 2 | 51 | 100 | 0 | 8dd4259f |
| Road signs, bus signposts and median poles | 014a1c7d | 51 | 1698 | 250 | 1 | 55333229 |

The CSV includes primary solids and collision IDs for every listed model. Both Italy street-light records have the same truncated display name and distinct solid/collision identities. Three utility-pole models have no placed smackable registration in this inventory. These are `XO_ElecPoleW_1b_00` (84 placements), `XO_PowerPoleA_1b_CK_00` (223) and `XO_PowerPoleB_1b_00` (25). Their names and shapes do not establish a falling behavior. Separately registered pursuit-breaker supports and sailboat masts have their own attributed owners and sequences.

## Sequence and body behavior

- Street-light controller `47acb450` moves from Default to Damaged on WORLD_DETACHED. One action sends the TRAFFICPOLE system its pole_fallen stimulus over a 20-unit radius. The forwarding handler at `63ad00` calls `62fa50`. The latter queues a per-recipient event for registered models with a valid handle and distance squared strictly below radius squared. Traffic cable `8dd4259f` consumes this specific system/stimulus pair. Marker availability controls which sparks, fragments and explosions can execute.
- Cable-light controller `8baf9651` moves from Default to Damaged on OBJECT_COLLISION / IMPACT_1. Its CABLE_DOWN action list has two marker-guarded spark events and EWakeObject. At `63c210`, EWakeObject resolves the target and calls the smackable wake interface. The contact callback at `6772c0` requires a magnitude of at least 1. For type 1 with another owner, `669e30` calls `669d70` with OBJECT_COLLISION. Even the lowest qualifying tier dispatches IMPACT_1, the first key at `905d28`.
- Fragment word 6 scales inherited linear and angular velocity. Callback `6704b0` gets both vectors from the owner's rigid body, slots +24 and +28. They populate sequence context +20 and +30 at `91f170`. The fragment handler at `63b320` scales the captured vectors before setting both velocities on the child. Word 10 takes the separate visual-only spawn path, with no physics factory. The simple leaf body is configured with flags `20b` at `684ee7`. These disable simple/full body contacts and enable position and orientation integration.
- For EPlayObjectEffect, `62f610` passes static word 1 to `623c40`, which writes the pointer to event +8. The consumer `63aa10` requires this pointer. A null resource suppresses the effect even when the event has a nonzero attachment key.
- On each simple-body tick, `684f10` takes the vertical acceleration from the owner's physical layout at +f0, multiplies by mass and calls the body's force slot +8c. The simple-body integrator advances linear position and orientation. The recovered tick contains no terrain contact query.
- `63b120` constructs explosion target flags. `670030` evaluates existing contacts first, then grows the sphere by expansion speed times tick duration, retiring it when the next radius exceeds the maximum. `66ff10` filters the owner when affect-source is clear and enumerates its body's interest bits. `66fe00` tests strict combined bounding-sphere overlap followed by the oriented box/sphere narrowphase, dispatching its calculated contact normal and point. The recipient may be considered again on subsequent ticks.
- Smackable callback `677100` checks the smackable target bit and positive attribute `360552da`. Its target radial speed is expansion speed times that attribute. It takes the current velocity at the contact point and applies the positive radial speed deficit times mass divided by tick duration as a normal force at that point. The receiver dispatches EXPLOSION and also DAMAGE when the native damage flag is present. There is no independent pin-state branch in this callback.
