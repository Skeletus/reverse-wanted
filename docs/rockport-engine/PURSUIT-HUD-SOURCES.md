# Original PC pursuit HUD file map

The running chase uses **HUD_SingleRace.fng**. This FEng package is embedded
in the shared driving bundle. The on-road meter is built from multiple
objects. Searching for a file named after the meter misses them.

## Where to look

Paths are relative to the installed game. Offsets below refer to this PC
build. They are byte offsets in the uncompressed bundle.

| File | Verified contents |
| --- | --- |
| `GLOBAL/InGameB.lzc` | The loader at `0x666aa0` requests this JDLZ stream. Its decoded bytes match the installed `GLOBAL/InGameB.bun` exactly. |
| `GLOBAL/InGameB.bun` | Chunk `0x30203` at `0x7f1f0`. The `FEn` package starts at `0x7f1f8`, length `0x237d8`. The name at `0x7f220` is `HUD_SingleRace.fng`. Internal path `Global\FEng_Screens\Stripped\HUD_SingleRace.fng`. |
| `GLOBAL/InGameC.BUN` | Same HUD package bytes at `0x7f218`, after header `0x7f210`. The presence of a second copy does not establish when it is used. |
| `GLOBAL/HUDTEXRACE.BIN` | Pursuit panel artwork, police and hiding icons, radar, infraction icon and helicopter sight. |
| `GLOBAL/InGameA.bun` | Meter backing, additive strip, timer, Heat, helicopter and minimap markers. |
| `GLOBAL/GLOBALA.BUN` | `BASEPOLY` and the body font metrics and atlas. |
| `GLOBAL/GLOBALB.BUN` | Damaged and disabled police icons, glow and milestone images. |
| `LANGUAGES/English.bin` | Localized strings resolved by the text objects' `SH` properties. |

## Live objects

The package has 372 object records, 69 resource requests and 686 script
records across the whole driving HUD. The positions below are static object
pivots, after applying parents and the 640 × 480 viewport origin. Animations,
alignment, runtime visibility and widescreen anchoring can affect the displayed
positions. Each offset identifies the `ObjD` tag in `InGameB.bun`.

| What appears | Object IDs | File offset | Static pivot or role |
| --- | --- | --- | --- |
| Busted / Evade group | 1010305 | `0x8bdf8` | Bottom center, hash `0x7b422ba3` |
| Busted label | 1010310 | `0x8c638` | (220.5, 417.05), key `0x532b5186` |
| Evade label | 1010309 | `0x8c458` | (423.5, 417.05), key `0x85f3fdc4` |
| Meter strip | 1010755 | `0x8c81c` | (321.5, 436.05), 216 × 5 |
| Backup | 1011492, 1011508 | `0x8debc` for label | (320.5, 441.05), label and countdown |
| Police counts | 1011156 | `0x89b1c` | Above meter. Text objects 1029065, 934405 and 1010245 from left to right |
| Cooldown group | 1028320 | `0x8e350` | Hash `0x84a226ec` |
| Cooldown strip | 1028325 | `0x8eb94` | (322, 436), 216 × 5 |
| Hiding and cooldown labels | 1028337, 1028323 | `0x8f578`, `0x8e990` | (320, 417) and (319, 440) |
| Clock and bounty group | 958430 | `0x92054` | Upper right, hash `0xde89e070` |
| Timer value | 958250 | `0x92cf4` | (611, 35) |
| Bounty value | 958790 | `0x92a90` | (612, 66) |
| Infraction text pair | 959626, 1029632 | `0x86fb0`, `0x87248` | Near (97, 93) |
| Radar backing | 968063 | `0x891cc` | (319.5, 39.05), separate radar controller |

Group 1010305 uses `Outrun_Backing.tga` twice, objects 1010306 and
1011461, with opposite signed dimensions. The colored pieces use `BasePoly.tga`
objects 1010632, 1064652, 1010714, 1064670 and 1010656. Group 1028320
has its own backings 1028321 and 1028335 plus the car icon 1028520.
`Pursuit_Backing_Top` and `Pursuit_Backing_Bottom` belong to the **upper
right** time and bounty group.

## Texture lookup

These are texture keys found in the local TPK indices, distinct from FEng
object hashes. Names omit file extensions.

| Bundle | Resource keys |
| --- | --- |
| `InGameA.bun` | `OUTRUN_BACKING 0xbe8998da`, `BASEPOLY_ADD 0x2e73a206`, `TIMER_ICON 0x9afdd528`, `INFO_FLASHER_PANEL 0x0cc087fe` |
| `InGameA.bun` | `MINIMAP_ICON_PURSUIT_BREAKER 0x997a2868`, `MINIMAP_ICON_HIDING_SPOT 0xdc3c0449`, `SAFEHOUSE_ICON 0x32665a8a`, `HELICOPTER_MINIMAP_ICON 0x586874a0` |
| `GLOBALA.BUN` | `BASEPOLY 0xc6afdd7e`, `FONT_MW_BODY 0x545570c6` |
| `HUDTEXRACE.BIN` | `PURSUIT_BACKING_TOP 0xa0f6f97b`, `PURSUIT_BACKING_BOTTOM 0xe40a919d`, `PURSUIT_LEADERLIST_PULSE 0x23db688b` |
| `HUDTEXRACE.BIN` | `COPS_ICON 0x3787231c`, `HIDE_CAR_ICON 0xf172b456`, `GENERIC_INFRACTION 0x13da8128`, `HELICOPTER_LINE_OF_SIGHT 0x21390e47` |
| `HUDTEXRACE.BIN` | `RADAR_ICON 0x6ccbbbf1`, `RADAR_DIRECTIONARROW 0x24196ad4`, `RADAR_BACKING 0x839e7d77`, `RADAR_LEDS_COLOR 0x0ca9e96e`, secondary mask `RADAR_LEDS 0x6ccd6830` |
| `GLOBALB.BUN` | `COPS_DAMAGED_ICON 0x88e8de9e`, `COPS_TAKENOUT_ICON 0x0fe608e6`, `ICONSELECTION_GLOW 0x5fbba846` |
| `GLOBALB.BUN` | `MILESTONE_PURSUIT_MAXTIME 0x831b7ebe`, `MILESTONE_COST_TO_STATE 0x87807869`, `MILESTONE_ROADBLOCKS 0xc43959d2`, `MILESTONE_SPIKESTRIPS 0xe621b2ef` |

## Related packages

These also occur in `InGameB.bun`. Each is a `0x30210` chunk with a
four-byte key before the JDLZ payload at header offset + 12.

| Header | Package | Contents or role |
| --- | --- | --- |
| `0x486f0` | `InGameMilestones.fng` | Separate milestone screen |
| `0x51d90` | `InGameBounty.fng` | Separate bounty screen |
| `0x5f410` | `InGameBusted.fng` | Three text objects |
| `0x5fc10` | `BUSTED_OVERLAY.fng` | Police camera overlay with TV mask, noise, crosshairs and recording labels |
| `0x79f00` | `PostRace_Pursuit.fng` | Pursuit results and infraction entries |
| `0x7d010` | `PostRace_MilestoneRewards.fng` | Milestone rewards |

The separate ticket screen `Infractions.fng` is at `0x538a60` in the
**decompressed** `FRONTEND/FrontB.lzc`. The `GLOBAL/DYNTEX.BIN` index
contains `BUSTED_ENG` and `EVADED_ENG`. The ticket screen references
`BUSTED_ENG`. The live meter labels instead resolve through the language file.

## Native checks

REA and Ghidra 12.2 analyzed the local x86 `speed.exe`, SHA-256
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
These are static findings. No original-game runtime trace was recorded in this pass.

- `0x5694e0` selects `HUD_SingleRace.fng` by default, with distinct drag and split-screen cases.
- `0x5a6600` constructs the driving HUD. Its call at `0x5a6aa0` enters `0x59fc80`, which resolves the common pursuit panel, meter, counts, bounty, cooldown and backup groups. The same driving HUD constructor also calls `0x59f440` for milestones, `0x59cc30` for radar and `0x59cec0` for [Heat](HEAT-HUD.md).
- The pursuit controller's table at `0x8a2468` points to `0x57aee0` in its second slot. The update references the meter at `+0x74` and cooldown at `+0x80`. Both groups contain script hashes `0x5079c8f8` and `0x033113ac` matching APPEAR and LEAVE, with a duration field of 300. Two additional transition hashes are `0x92975065` and `0x13f51124`. Their names and playback timing remain unverified.
- `0x57aee0` updates five signed meter sections, triggers the backup alert at ten seconds and delegates time display to `0x6547a0`. The timer uses 4,000 ticks per second and displays hundredths until the hour mark.

## Runtime integration

The [HUD loader](../../crates/rockport-runtime/src/hud_assets.rs) binds the
installed package's resource requests to texture indices and English labels.
The [live controller](../../crates/nfsmw-render/src/hud/pursuit/live.rs)
keeps selected objects and their parents, samples the installed
[animation tracks](../../crates/nfsmw-formats/src/feng/script.rs) and
applies parent transforms, signed dimensions, tint, opacity and UV offsets.
The side panels stay anchored to the viewport edges. The meter and radar
stay centered. The radar LEDs use the second texture as a mask.

The driver supplies the signed meter inputs, backup time, police counts,
ticket ages and bounty. The visible clock pauses during cooldown while
the animation clock continues. Phase changes use a 300 ms blend between
the two installed meter groups. The transition selection, alert timing,
patrol radar strength and milestone rotation are runtime interpretations.

The [arrest camera](../../crates/nfsmw-render/src/hud/pursuit/arrest.rs)
uses `BUSTED_OVERLAY.fng`. The [escape summary](../../crates/nfsmw-render/src/hud/pursuit/outcome.rs)
uses `PostRace_Pursuit.fng`. Compact summaries and the arrest heading
use the English title images from `DYNTEX.BIN` when present. The local
garage keeps its own fine, strike and early-release controls.
See [verification and captures](PURSUIT-EXTENSIONS.md#verification).

## Inspection artifacts

Local inspection outputs are under `target/pursuit-ui-source/`. The object
index is `HUD_SingleRace.objects.tsv`, the REA export is
`rea-pursuit-hud.json` and the focused Ghidra listings are under `seeds/`.
The TSV includes local positions, static pivots, signed image dimensions,
raw BGRA channels, selected English labels and script offsets. Group names
are descriptive annotations. Object and script offsets point into the
uncompressed B bundle.

