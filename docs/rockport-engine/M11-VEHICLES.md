# Career vehicles

## Dependency audit

M8 supplies the working vehicle builder and the original police handling, tire,
suspension and sound adapters. Its test rig attached the selected vehicle to a
police scenario, unsuitable for an ordinary driver. M9 adds racer definitions,
the stock model loader, rival driver logic and a race grid. Its stock scene
path did not apply a saved car or visual preset. At inspection the tree had
no independent M10 dealer, purchasable performance package installer or
persistent garage service. The BMW viewer and police vehicle picker had
different purposes. M11 extends these loaders and retains the existing fixed
step, collision, camera, rendering, engine mixer and streaming paths.

## Data and verified joins

The following are local PC carrier SHA-256 digests. No game content is shipped.

| GLOBAL file | SHA-256 |
| --- | --- |
| FE_ATTRIB.bin | `B4F78DF4A83F3D36E961B43CFD635ED1750666A051260E27620CC2F254B9BCCA` |
| ATTRIBUTES.bin | `3D0362F2C052B2F93576852F504CB7806B14EEFBF83B8531D45DC1D430EC6337` |
| GLOBALB.BUN | `A5C9A3D5365117637AB815FB16A28DFC65D6E44857B008FDED219F298052E58C` |

The VPAK reader accepts the FE NrtP zero alignment word. In the installed
vehicle collection each inherited `frontend` reference selects one FE layout.
At +0x4c is the cost. Bytes +0x58 and +0x59 give the dealer flag and
defeated rank. The observed roster contains 32 purchasable models. The four
rank 16 entries cost 26,000 for COBALTSS, 27,000 each for IS300 and PUNTO,
and 35,000 for GTI. Availability and affordability are separate.

The inherited FECarPartInfo array (0x1002ea65) uses 12-byte records with
level at +0 and price at +8. Its first and last entries are excluded from
normal purchases. For each vehicle the pvehicle count limits the applicable
tiers at the top of this array.

| Category | pvehicle count offset | Regular prices by FE level |
| --- | --- | --- |
| Engine | 0x28 | 5,500 / 14,200 / 29,800 / 98,000 |
| Transmission | 0x2c | 4,800 / 12,200 / 32,000 / 75,200 |
| Nitrous | 0x30 | 4,900 / 12,500 / 18,000 |
| Brakes | 0x34 | 3,100 / 5,200 / 11,400 / 26,800 |
| Tires | 0x3c | 1,400 / 4,800 / 11,800 |
| Forced induction | 0x44 | 5,400 / 25,000 / 76,000 |
| Suspension | 0x48 | 3,600 / 7,600 / 10,000 |

### Standalone performance packages

The installed dealer inventory has 598 vehicle and stage combinations.
The reader joins FE levels, prices, and powertrain references on the class
keys. It checks that the level 7 performance reward has a zero price. The
engine on the Carrera GT has a count of one, so its only regular package
is FE level 4. A Punto has four regular engine levels.

The following addresses refer to the local PC `speed.exe` with SHA-256
`80774C2E5D619B4F120B48D4462896FD504C263399D203A238769CFFDE1D253C`.
The [Ghidra script](../../tools/M5Focused.java) can export these routines
with explicit disassembly seeds.

* `0x678ad0` divides the relative stage by the vehicle's upgrade count.
  `0x678730` selects the last two entries from a two- or three-entry
  reference array. For a three-entry array, entry zero is stock.
* `0x7b6439` and `0x7b33fc` select the title using the relative stage plus
  six minus the vehicle's count. This is also the FE level plus six minus
  the category maximum. `0x7a5ee0` returns the corresponding language key.
  `PN_LEVEL_3` through `PN_LEVEL_6` in Labels.bin and English.bin are Race,
  Pro, Super Pro and Ultimate. Three-level categories start at Pro.
* `0x677ce0` uses the larger live array count. The float and axle routines
  at `0x676280` and `0x672bc0` weight the endpoints by 1 − t and t. An
  absent value contributes zero. For instance the first transmission
  package on the Cobalt SS supplies a sixth forward ratio of 0.59 × 0.25.
* `0x8f87a0` contains seven 28-byte descriptors. The word at +0x14 selects
  one array in the inherited `junkman` collection (0x171737e9).
  `0x677fe0` checks eligibility. `0x672f50` accepts a factory turbocharger
  or supercharger when either boost endpoint is positive. `0x66bb80`
  checks for positive nitrous boost and duration.
* `0x678150` and `0x677b20` apply those arrays after the regular packages.
  The 20 records contain a class, an attribute key and a float multiplier.
  The [Junkman reader](../../crates/rockport-assets/src/garage/junkman.rs)
  maps the keys to the class descriptor offsets. As in `0x6761a0` and
  `0x672ca0`, the multiplier affects each live array element or both axles.
  For example the engine marker multiplies the torque and drag curves by
  1.10, while the suspension marker multiplies drag by 0.90.
* `nos` (0xb1669f64) uses a 32-byte layout. `0x692930` reads the two-second
  cooldown and interpolates recharge times from 50 seconds at 50 mph to
  30 seconds at 100 mph. `0x66bc10` and `0x66bc40` consume boost at +4
  and duration at +0x10. With neutral tuning, the top package adds 1.0
  to the torque multiplier for five seconds. Junkman changes these values
  to 1.02 and 5.5 seconds.

### Existing vehicle appearance data

GLOBALB chunk 0x30220 has 0x290-byte preset rows. Model and preset strings
begin at +8 and +40. Slot keys at +0xbc, +0x110, +0x158, +0x15c, +0x168,
+0x190 and +0x194 select body, spoiler, roof scoop, hood, wheels, paint and
vinyl. The 14-byte GLOBALB records under 0x80034602 / 0x34604 join on
key and slot. Byte 5 carries the level in its upper three bits. Byte 7
identifies the car for model-specific hoods. The word at +8 indexes
the 0x34606 names in units of four bytes. The word at +10 addresses
lists in 0x3460c, which index eight-byte 0x34605 attribute records.
RED, GREEN and BLUE supply the base coat. Car-specific vinyl and mask keys
resolve in the model's own VINYLS.BIN. The car table in 0x34600 begins
with eight alignment bytes and contains 208-byte records. The last word
selects an installed paint key for every racer, including GLOSS_L1_COLOR40
for GTI. This supplies the base coat when a player has no paint override.
All ten custom HUDs use the original
dial range switch and the corresponding two-digit base-33 key delta.

The dealer also reads FECarPartInfo for bodykits, spoilers, roofscoops,
hoods, rims, paint, vinyls and huds. Levels 1 through 6 are regular store
items up to the maximum for each category. Slot keys for the model must
resolve in its own geometry or in the shared accessory carriers. The GTI
has four available kits even though its GLOBALB records go up to kit 05.
BODY08 lacks a complete vinyl pair for twelve models. The inventory omits
unavailable kits and designs. Every save or launch document with visual
overrides goes through the same model-specific compatibility checks at load.
Paint costs 500, 1,000 or 1,500 depending on its level.

## Runtime integration

The career controller writes the model, optional preset, integer performance
stages, Junkman markers, tuning, visual part keys and transmission choice into the `career_vehicle`
field of the launch document. Preparation resolves the model in the existing
racer, police and challenge civilian rosters. File paths always come from
these definitions. A mismatched preset fails before session construction.
The same selection applies in roam and races. Authored opponents with
matching preset names also use the installed car appearance. The dedicated
BMW scene remains available. The introductory M3GTRCAREERSTART uses its
distinct pvehicle 0x39dae0f8. The later BMW retains the established player
configuration.

The asset loader reuses original wheel pivots and scales the radial axes of
aftermarket wheels to the car's tire radius. The WHEELS texture pack uses
format 21 (A8R8G8B8), decoded from little-endian BGRA into the existing RGBA
texture representation. Roof scoop and spoiler positions and normals use
the car's 0x13401a ROOF_SCOOP and SPOILER matrices. Carbon hoods bind
the shared CARBONFIBRE texture. Added exterior parts use the base coat
independently of the vinyl compositor on the body panels.

## Independent choices and limits

- The original discount rules have yet to be measured. Sound selection distributes
  the engine stages across the installed reference array 0x50eab0e6.
  The auxiliary CAR66 graph can be unavailable for another engine bank.
  Its GIN recordings and the shared tire, shift and world buses remain active.
- Backroom choices use level 7 visual records where available. Body and
  paint have no such records. The policy offers the highest installed kit
  for the model and level 3 colors. Spoiler family selection uses observed
  preset associations and model families. Native materials, vinyl tint
  parameters, decals and wheel paint remain open.
- Rival performance and difficulty continue to use M9.

## Reproduction

Set `NFS_MW_ROOT` to the supplied installation. From the workspace run

```powershell
cargo test --offline --locked -p rockport-assets --lib garage
cargo test --offline --locked -p rockport-runtime --lib garage::tests::installed_player_fleet -- --ignored --nocapture
```

The asset tests check dealer records, invalid slot assignments and every
progressive performance installation. They also verify the seven Junkman
effects on all 32 dealer models, including factory induction eligibility.
The original M11 installed fleet test passed all 183 configurations in
16.08 seconds. It resolves 70 challenge assignments, 15 rank
assignments, both BMW selections and each of the 32 dealer cars at stock,
with regular store parts and with backroom choices and maximum
performance packages. It exercises every custom HUD. For units
using the general vehicle builder it also loads the engine profile and
applies throttle for three seconds at 120 Hz on a flat collision surface.
This measures asset compatibility and launch behavior. It does not exercise
AI outcomes, stage pacing, visual parity or a full original-game comparison.
