# Original prop inventory

Reproduce the exhaustive read-only scenery census with
`cargo run -p nfsmw-formats --example m63_inventory --offline` (see the example's
arguments and `inventory/README.md`). `inventory/placements.csv` retains all
77,783 scenery placements, original keys, transforms, raw metadata and ownership.
Name-search candidates are discovery hints, not physical classifications.

`tools/m63_collision_inventory.py` inventories original collision resources and
physical registrations. `inventory/prop-placement-34027.json` retains13,484
64-byte records; `cone-34027-exact-joins.json` closes all294 cone-class joins.
The exact join uses global34108 handle entries, sceneID and placement ordinal.
Spatial agreement independently corroborates it but does not select the match.

| Original visual | Attribute | Collision | Found | Runtime | Classification |
|---|---|---|---:|---:|---|
| XO_TrafficConeA_1b_00 |390ca828|1d7d816e|145|145|Verified movable |
| XO_RWPilonA_1b_00 |390ca828|2eb0fbcb|149|139|Verified movable;10 scaled variants unsupported |

The supported runtime export is `inventory/supported-runtime-props.csv`.
`cargo run -p rockport-assets --example m63_props --offline` reproduces it with
the original installation configured. Do not relabel the broad census's unknown
entries as static, visual-only, or dynamic merely because their names look familiar.

Original cone box half-extents are[.263,.370,.263], local center[0,.370,0]. Pylon
half-extents are[.269,.692,.269], center[0,.705,0]. Both use mass100, inherited
inertia multipliers[1.5,1.5,1.5], and original gravityY=-13. The doubled cuboid
inertia is recovered from688660; these values are not real-world guesses.

Classification status for the remaining resources is unknown/unsupported unless
separately evidenced. No ordinary breakable mesh/fragment set is runtime-supported.
Large Pursuit Breakers, police and mission/scripted activation remain outside scope.

The [lightweight-prop stability investigation](lightweight-prop-impact-stability/README.md)
subsequently recovered field `1f989f01`: all 284 supported placements bind the
unpinned cone attribute collection with this Boolean true. RBVehicle uses a
vehicle-unaffected pair response for that configuration, while the prop still
receives impact motion. This rule is asset-driven, not inferred from the 100-unit
mass or from the cone/pylon visual name.
