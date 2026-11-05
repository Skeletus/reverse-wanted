# Original prop placement and collision bindings

Reproduce with `python tools/m63_collision_inventory.py` after generating
`placements.csv`. Inputs remain read-only. Source hashes and bounded parsing
failures are retained in `collision-chunk-summary.json`.

## Exact registration-to-scenery join

The native loader (6829d0/6828d0/681620) reads leaf 34027 with a 16-byte aligned
header, signed scene ID at +8, signed record count at +c, and 64-byte records.
Each record retains original rotation float4, physics position float4, collision
key +24, smackable attribute key +28, scenery handle +2c, flags +34 and runtime
slot +38. Additional words remain opaque.

Global L2RA leaf 34108 at file offset `0x490b0` contains 22,340 six-byte handles.
Native 7311f0 binds its payload directly; 723c90 resolves handle * 6; 7313c0
checks signed scene ID and placement index. Each handle stores signed scene ID,
signed placement ordinal, flag byte and one retained opaque byte.

All **13,484** original 34027 registrations resolve uniquely through this exact
handle table to scenery records in their owning disk section. `prop-placement-34027.json`
retains the complete join. Spatial nearest-neighbor searches are not used for
admission or identity. Scene-to-physics translation `[-y,z,x]` corroborates the
cone/pylon joins independently; CSV decimal roundtripping introduces at most
0.000233 m difference in that subset.

`cone-34027-exact-joins.json` contains all 294 registrations with attribute key
`390ca828`, split into:

| Exact scenery name | Instances | Collision key | L2RA header offset |
|---|---:|---|---:|
| XO_TrafficConeA_1b_00 | 145 | 1d7d816e | 1244480 |
| XO_RWPilonA_1b_00 | 149 | 2eb0fbcb | 1248272 |

Both referenced 3b901 collision models contain one record with flag40,
identity quantized quaternion, zero translation and no children. Cone quantized
extents are [263,370,263], pylon [269,692,269]. Raw records are preserved in
`collision-models.json`; native reconstruction evidence establishes interpretation,
not these byte counts alone. This document establishes placement/resource binding,
not mass, destruction, sound, movement parity or runtime implementation support.

The older `cone-34027-candidates.json` is historical spatial-search output;
the exact-joins file supersedes it.

## Current catalog support boundary

The immutable runtime asset catalog supports **284 registrations**: all 145 cones
and 139 pylons. Ten pylons have authored horizontal scale approximately 1.6482
and nonunit native source quaternions. Their native physical transform conversion
has not been established; the loader retains their original static visuals,
emits diagnostics and does not tag them for dynamic rendering. This exclusion is
configuration-based after the exact handle join, not appearance-based discovery.

`supported-runtime-props.csv` supersedes the broad discovery CSV's unknown
classification for these 284 identities only. Reproduce with:

```powershell
cargo run --offline -p rockport-assets --example m63_props -- 'D:/NFS MW/Need for Speed Most Wanted 2005' > analysis/m6.3/inventory/supported-runtime-props.csv
```

The catalog decodes cone-class mass100, inherited inertia multiplier[1.5,1.5,1.5]
and referenced rigidbodyspecs/smackable gravity **-13.0** at layout+f0. It computes
inertia using the recovered 688660 formula and original box extents. Local center
comes from the separate66b520 source query at model+18/+1a/+1c: cone[0,.370,0],
pylon[0,.705,0]. This is distinct from primitive-local translation at model+8.
The original body pose remains at the scenery origin; simulation owns any COM
representation. Effect dependency IDs are decoded but playback is not implied.

All 294 source records pass the ordinary CareerGame loader mask0x40000; none
has that flag. All pass the scenery player-view flags gate and none has the
handle hidden bit0x10. Bit1 occurs on123 records but is not rejected by ordinary
CareerGame mode0. Frustum visibility must not redefine physics identity/residency.

Installed tests pass for the 284-supported/10-diagnostic census and real sector
171/1848 draw ownership: only exact supported original mesh submissions receive
the `:m63` marker; there are no added replacement draws. Initial vertices remain
the original baked geometry. These tests do not establish dynamic trajectory parity.

## Other bounded searches

- 488 collision-model chunks were found: 405 in L2RA and 83 in GLOBALB, with
  461 unique keys. No streamed 3b901 models were found.
- All GLOBAL .BUN/.BIN files were inspected, including raw key searches for files
  whose framing is unsupported. Six such framing failures are explicit in the
  summary; .LZC and other game directories were outside this scan.
- 8,332 CARP entry descriptors are preserved in `carp-entry-metadata.json`.
  Arti contains 7,544 ca model entries, 390 Name entries and 390 ci entries.
  Name payloads identify sectors. No supplied key appears in CARP payloads in
  either byte order. This is a bounded negative result, not proof of an absent
  runtime physics registry.

## Parser verification

`nfsmw_formats::props` implements checked parsing and keeps unresolved words raw.
Synthetic tests cover all 16 absolute alignment offsets, exact metadata, negative
counts, truncated buffers, offset overflow, nonfinite transforms, signed handle
indices, duplicate/truncated tables and retained flag bytes. The installed asset
test scans all 720 sections, verifies 13,484 registrations, joins all 294 cone/
pylon records via handles and checks their exact model names and positions.
