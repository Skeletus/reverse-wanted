# Model-specific release effects

The 99 phone booths and 204 parking meters use distinct original solids, collision records and scripts. Both release the `hitcoin1` effect at collision marker `a51326af`. The original lists contain 15 actions each. The other effect, explosion and fragment actions miss their required immediate-child bindings on these two models. The reconstruction checks those conditions while loading the resources. A matching attribute alone cannot select this behavior. [Per-model bindings](MODEL-ACTION-BINDINGS.json)

The shared particle system resolves group `36efce72` through `102985e8` to emitters `12939cf4` and `746d82d5`. It loads the original 32 × 32 `FX_BEAN_BLEND` texture, key `8d746d76`, alongside the second emitter's dust texture. Sound node `ef1ffa1a` selects eight bank variants. Host scheduling, random-number ordering and spatial mixing still require matched original measurements.

The eight added glass models share smackable `1d5f6d70` and sequence `d6e6c98f` across 29 placements. A threshold of 150 releases the model and starts the original sequence. Each binds two to six shard solids and plays `sfx_glass_shatter`. Only the low glass rail and front bus-station door bind the extra source `glasstrail1` markers, two and five respectively. Detached shards use their own collision and sequence. The installed resource retains each shard's point list or box fallback as applicable. [Native placement and resource inventory](ORIGINAL-INVENTORY.json)

The hydrant illustrates why testing marker binding per model matters. Its script contains a fountain effect, but the required marker `cb4cfaf6` is absent among this collider's immediate children. The native marker search returns zero in that case. The shared runtime releases the hydrant while suppressing that effect. [Native marker search](marker-guards-native/exports/0x620c60.txt)

## Forest shrub

The shrub has a **present** explosion marker `d843cab9`. Its original action requests speed 2 and radius 3. The event validates its owner, timing, radius and marker, transforms the local point, constructs a typed packet and requests the registered `Explosion` factory. Startup installs callback `00688ed0` under that name. The callback checks the packet and simulation state and allocates a 216-byte simulation object. This path affects simulation owners beyond the source prop. Per-recipient force, damage, exclusions, timing, attached leaf and dust effects, and restoration need executable or matching runtime evidence before the shrub can enter the catalog as playable. [Action handler](marker-guards-native/exports/0x63b120.txt), [packet](direct-probe-native/exports/0x6300b0.txt), [factory registration](explosion-factory-native/exports/0x887310.txt), [factory callback](explosion-factory-native/exports/0x688ed0.txt)

The shrub packet sets affect-source and exclude-vehicles, with zero damage and include-players flags. Its other bound effect at marker `7560b5e6` uses alternate effect key `b2d7260c` and no string tag. The owner also binds three fragment actions. [Action fields](MODEL-ACTION-BINDINGS.json), [simulation object constructor](explosion-factory-native/exports/0x6872d0.txt)

## Controllers sharing a sequence file

The 73 original L2RA sequence tables contain 75 named controllers. Each controller name has a matching `6545` descriptor with its own state root. Table offset 1,139,360 contains both `seafoodpatio_frag` (`471f0cf7`) and `seafoodpatio_seq` (`cf670e7b`). Their descriptors point to different state entries. The asset index preserves both keys and shares the containing table. The model audit follows each controller's state, transition and schedule tags to the reachable action lists. [Installed carrier search](continuation-validation/installed-sequence-carriers.tsv), [per-model action bindings](MODEL-ACTION-BINDINGS.json)

The patio and shack roof use the second controller. It reaches 31 action records, including area stimulus, cinematic and pursuit events, an explosion, model hiding and moment streaming. These dependencies block play in the reconstruction. The two other `cf670e7b` matches in movie data are byte matches outside a prop sequence table.

## Railroad crossing arm and pay-and-park machine

The railroad crossing arm uses smackable `1220b451`, solid `3b470174` and collider `cc2ef899` at six placements. Its 13-entry impact list binds wood dust at `7f05c3a0` and impact dust at `e94f3264`. The three bound child solids are `c3aaf9b2`, `c3aaf9b0` and `c3aaf9b1` in dispatch order. The third successful spawn requests source hiding. The final lane test observed one BMW contact, one release and three fragment uploads before reset. [Installed action bindings](MODEL-ACTION-BINDINGS.json), [BMW sweep](continuation-validation/final-catalog/stdout.log)

The pay-and-park machine at 29 placements uses a different source, `8a86ae4e/2bb9aa8e`. Its coin marker and two fragment markers all bind. Its source-hiding fragment has its own child contact primitive. The relative lifetime of the coin emitter and sound after the same-event source teardown remains unverified for this owner. [Per-model bindings](MODEL-ACTION-BINDINGS.json)

## Fixed propane base

Six propane-base registrations bind solid `65570cef`, collision `ea742239` and smackable `fcfb2505`. The original concrete-derived body has mass 500, no sequence and detach force −1. The promoted owner passes a zero threshold to the pin setter. The dynamic release test requires a positive threshold, so BMW contact leaves the base fixed. Both modes use the registered bounds and pin. [Original pin setup](native/exports/0x684df0.txt), [source placements](runtime-support-current.csv)
