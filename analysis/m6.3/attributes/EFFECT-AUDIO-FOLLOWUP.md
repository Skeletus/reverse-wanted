# Cone effect and audio dependency follow-up

Reproduce metadata with `python tools/m63_effects.py`. Output is
`effect-dependencies.json`: source identity, 14 selected effect/underlying records
including inheritance, native Effects literal evidence, and 13 environmental ABK
metadata inventories from the existing M5 reader. No PCM is exported or played.

## Corrected class identification

`ebcee74c` is the VLT hash of the original literal **Effects** at speed.exe
VA`8ab3a0`. Treat `cone_hit_car`, `cone_hit_world`, and `smackable_break` as
effect records. Their names alone do not establish an audio-only type. The previous
attribute README now uses effect references consistently.

Effects schema V+`13548` declares a16-byte dense layout. Cone_hit_car has
class/node reference `fbffb107/cbc86bba`; cone_hit_world references
`fbffb107/c8bf234b`. `fbffb107` has zero-byte dense layouts and seven sparse
schema entries, so a census requiring a layout relocation would miss its records.

| Effect | Underlying field `c15856df` | Underlying field `dadb5580` |
|---|---|---|
| cone_hit_car | 167,168,169 | 170,171,172 |
| cone_hit_world | 173,174,175 | 176,177,178 |

Both records inherit `fcc8e754` signed16 values `[23000,27000,27000,27000]`.
These are source values; this pass does not call them volume units without the
consumer-to-mixer proof. Additional inherited arrays are retained as raw data.

## Native selection evidence

Bounded Ghidra exports are in `native/`, produced by:

```
python tools/run_m5_ghidra.py --project m63-audio --output ../m6.3/attributes/native 0x4c3e80 0x4c3980 0x4e52a0 0x4e4e70
```

Each export retains the executable digest, decoded body, pseudocode and assembly.
No original executable was run or modified.

- `4e4e70` explicitly constructs an attribute wrapper using class`fbffb107`.
- `4c3e80` collects four array counts via `4aac20/4aaca0/4aad20/4aada0`.
  The selected category is bounded by available counts and a scalar at owner+40;
  assembly includes the float selection arithmetic omitted by the decompiler.
  Do not port the pseudocode as exact arithmetic.
- Global`913c3c` increments; modulo the selected array count chooses an entry.
  This proves cycling selection in this routine, rather than independent random
  choice of a sample.
- Categories0/1 access `c15856df`/`dadb5580`; categories2/3 access
  `c9218f8c`/`efbca3c9`. Matching signed16 slots of `fcc8e754` are stored
  at owner+D0.
- The selected u32 is looked up through `45d380` in the registry reached by
  global`911fa8`, member+88, then+4. The returned entry+8 goes to owner+D8.
  This is an **indirection**, not evidence that the integer is a BNKl index.
- `4e52a0` reuses the existing guarded owner-update chain into`4d91d0`.
  `4c3980` emits a distance-dependent packet through another registry; its event
  and relationship to cone playback are unresolved.

## Bank census and remaining boundary

The inspected `Stich_Collision_MB.abk` has171 decoded BNKl samples and a171-entry
sound table selecting1..171. Cone world numeric IDs173..178 therefore **cannot be
used directly as indices of that bank**. The registry writer for `911fa8->88`, its
ID-to-resource mapping, and bank controller input must be recovered first.

Other inventoried banks include ENV_COMMON_MB (5 samples), FX_MAIN_MEM_MB (4),
FX_Misc_MB (5), Stitch_Static_MB (16), and Stitch_Whoosh_MB (23). File existence,
sample counts, and valid headers do not associate any sample with a cone.

`SOUND/EVT_SYS/STITCH_AEMS.csi` contains original labels AEMS_StichCollision,
AEMS_StichWhoosh and AEMS_StichStatic. Those names are leads, not a proven join to
the cone effect reference. CSI/controller semantics remain undecoded in this pass.

No exact event-to-bank/sample mapping, gain, positional playback, event gating,
effect visibility or original-game audio parity is claimed. Runtime audio must
remain unsupported for this set until the mapping is closed.
