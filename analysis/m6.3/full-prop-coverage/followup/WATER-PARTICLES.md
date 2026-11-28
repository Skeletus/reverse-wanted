# Water-barrel particle resource closure

Scope: original resource extraction and previously recovered native particle consumers. Original installation read-only. Not original-game recorded trajectories, visual parity, or audio playback.

## Exact resource chain

`waterbarrel_sm1` hashes to Effects `93793a27`. Its sparse `aba86e60` field relocates to A152716 and contains class `aba86e60`, node `898ee059`. That group is at A62232, with capacity6/count4/stride12 and, in original order:

| B30B18AF emitter | Texture | Active interval | Base lifetime | Rate |
|---|---|---:|---:|---:|
| `ff86e59c` | `a8f05a25` | 0.1 | 1.2 | 100 |
| `5a297789` | `0384c271` | 0.3 | 4.0 | 30 |
| `32839674` | `cd721cc9` | 0.3 | 1.0 | 60 |
| `6cff6f55` | `a8f05a25` | 0.1 | 1.0 | 30 |

`water-particle-profiles.json` retains full dense bytes, offsets and sparse fields; `water-effect.json` retains the Effects inheritance and sound references. The tools use exact VPAK relocations, not a search-name substitution. `particles::load_water/decode_water` accepts this exact four-entry group and validates the existing finite/ordinary-billboard contract. It also requires the original zero atlas/directional-speed/gravity fields and explicit one-shot flag. The runtime must use a separate water group, not a glass profile under a new name.

Effects inheritance is `93793a27 -> 5622bef4 -> 28024d8f -> ce70d7db -> eec2271a`. The first inherited `a9402c33` strength curve is Effects/default at A150192: `[0,1,0,0]` in constant/linear/quadratic/cubic order. All earlier records lack that field. Native `786c40` / `768980` retained in destruction-effects/audio/exports6 and exports7 applies it to incoming vector magnitude and clamps0..1. The original barrel action's scalar1 therefore yields strength1. `0099cb26` is absent throughout this chain; it is not an asset-supplied nonzero velocity scale. The root effect additionally supplies audio coefficient field15e6552f atA152736; audio is separate and not implemented by this particle decoder.

## Original textures

`GLOBAL/InGameB.bun` contains all three referenced resources as plain PC TPK entries:

| Key | Name | Size | Descriptor offset | Alpha-test / blend bytes |
|---|---|---|---:|---|
| `a8f05a25` | FX_WATER02_BLEND | 64x64 | 3936 | 2 / 1 |
| `0384c271` | FX_SMK06_BLEND | 32x32 | 588 | 2 / 1 |
| `cd721cc9` | FX_SPARK03_ADDITIVE | 32x32 | 5176 | 2 / 2 |

Native6c6cc0/6c68b0 maps blend1 to SRCALPHA/INVSRCALPHA and blend2 to SRCALPHA/ONE. The spark-texture reference is original; it must not be removed because the effect name sounds like water. `destruction_particle_textures::load_water/decode_water` uses these exact resources, dimensions, names and descriptor modes, with the existing bounded TPK decoder. No generated spray image or generic glass texture is substituted.

## Runtime differences from glass that must be respected

All four profiles have C8=0,10C=0,114=0,CC=0,F4=0 and atlas90..97=0. They use ordinary nonanimated camera-facing sprites. Unlike the older glass subset, they have nonzero original acceleration:

| Emitter | Dense70 base acceleration | Dense10 variation |
|---|---|---|
| ff86e59c | [0,0,-3] | [0,0,-2] |
| 5a297789 | [0,0,0] | [0.1,0.1,-0.2] |
| 32839674 | [0,0,-8] | [0,0,0] |
| 6cff6f55 | [1,0,-1] | [2,1,2] |

The retained `native/particle/exports/0x509b30.txt` at50a17a..50a1e4 uses base-minus-variation plus twice the seeded random sample per axis. Signed variation values must remain signed. This branch writes acceleration without the emitter-basis multiplication used for velocity. Native508c30 at508f1b..508f66 uses acceleration*dt when dense108 gravity is zero; a nonzero gravity instead follows the separate vertical subtraction branch. Water profiles all have gravity0. Copying only the former glass random-seed advancement would silently omit their actual acceleration and is not adequate.

Dense112=1 explicitly terminates after the active interval. Native one-shot dispatch also ORs0x400000. Emitter intervals0.1/0.3 are independent of the barrel sequence's3-second action timer and independent of each particle's lifetime. Emission rate C4 and strength range C0=0/D4=200 remain original. The existing host120Hz stepping, RNG ownership, numerical and lifetime truncation limitations remain; no synchronized original-game parity is asserted.

## Marker and ownership requirements

The barrel effect marker `cb4cfaf6` must resolve through the original immediate-child collision lookup before emitting. Raw word10 removal and fragment actions are independent mechanisms. Emitters/particles should copy the resolved original world pose/vector, remain bounded, respect Pause, reset with the session, and be removed by source-owner sector cleanup. Merely decoding these profiles does not validate that runtime integration; parent validation covers the actual source release path.

Asset validation: the complete installed assets library test run passed22/22 with no ignored tests, including the original glass profile/texture tests and new water profile/texture mutation checks. `water-assets-tests.log` retains the command output. This establishes resource decoding/material contracts; parent runtime tests/captures establish actual event delivery and particle rendering separately.
