# M6.3 attribute evidence

Read-only inspection of `GLOBAL/attributes.bin`, 2026-10-31. Reproduce with
`python tools/m63_attributes.py`. `inventory.json` retains source SHA-256,
file/section offsets, schemas, record inheritance, field relocations, raw layouts,
and complete bounded array payloads. It contains 181 `smackable` records,
22 `rigidbodyspecs` records with relocated layouts, and nine explicitly selected
effect records with impact-related names. These counts are inventory counts, not
supported props. The effect selection is deliberately bounded; it is not a complete
sound census. Follow-up native hashing identifies class `ebcee74c` as **Effects**,
not a sound-only class; the initial sound-like naming was insufficient to classify it.

## Confirmed data relationships

- Class `smackable` hashes to `ce70d7db`; its schema is at V+`abc0`, with
  30 fields in the relocated table at A+`18770`.
- `smackable/cone` hashes to `390ca828`, record V+`d9f0`, file+`635f0`.
  Its 32-byte merged layout is A+`1bf10`, file+`1bf90`.
- The parent chain is cone -> lightplasticobject (`1c2cdf86`) -> plastic
  (`a08ba2da`) -> default (`eec2271a`). Names are matched by the existing native
  VLT hash to printable strings in the same original carrier.
- Cone layout float+`14` is **100**, float+`18` is **0**, bytes+`1c` are
  `[1,1,0,0]`. Schema field keys are respectively `4a56503d`, `be71dbad`,
  `1f989f01` and `6f002423`. The native owner investigation must establish
  semantics; the mass consumer at 688660 already reads owner layout+14.
  These values must not be replaced with a guessed real-world cone mass.
- Cone has two own immediate fields: `7e744600=3` and `6db7d192=25`.
  This inventory does not assign names or gameplay meanings to them.
- Default supplies `fb19212f` as float3 `[1.5,1.5,1.5]`. The existing 688660
  export consumes positive components of this key as inertia multipliers.
- Default supplies a class/node reference to `rigidbodyspecs/smackable`.
  The latter record is V+`3160`, layout A+`10530`, and has no own sparse fields.
- Default `ee0011e3` is false. Cone inherits false. The only true overrides
  in the inspected smackable records are SpikeStrip and woodsimplesmack;
  garbg_bag explicitly stores false. Native owner investigation associates this
  key with selecting SimpleRigidBody; it is not a generic dynamic/static bit.

## Material-specific effect associations

Cone inherits these arrays from lightplasticobject. Each row has stride32,
two class/node references and two trailing raw floats. Their trigger and float
semantics remain unresolved here.

| Attribute | Material reference node | Effect reference node | Raw trailing floats |
|---|---|---|---|
| `18915735` | `99da6531` carbody | `63322181` cone_hit_car | 1, 16 |
| `18915735` | `6e565f76` solid | `32cd2dc3` crate_hit_world | 1, 16 |
| `d9c6cdfd` | `eec2271a` default | `060881b5` cone_hit_world | 1, 5 |
| `e3167336` | `eec2271a` default | `060881b5` cone_hit_world | 1, 16 |

Material reference class is `fb111fef`; effect reference class is `ebcee74c`.
The latter schema has20 entries at V+`13548`. Direct record references establish
these dependencies; names alone do not establish audio, native trigger or playback.
The archive contains `SOUND/IG_GLOBAL/ENV_COMMON_MB.abk`,
`FX_MAIN_MEM_MB.abk`, `Stich_Collision_MB.abk` and `Stitch_Static_MB.abk`, plus
`SOUND/EVT_SYS/ENVIRO_AEMS.csi`. Their filenames are only discovery leads;
this pass does not map the above events to sample IDs, decode/play samples,
or validate gain, retrigger suppression, or positional mixing.

## Unresolved boundaries

- No world-placement-to-smackable join is established by this attribute pass.
  The cone scenery tail candidate `cc91ddbe` has no raw u32 match in either
  section of attributes.bin, and no matching VLT/binary hash among its printable
  names. This bounded absence does not disprove an indirect runtime lookup.
- Layout first words `ddd8fb1d d80175a1 f028f877` include the VLT hash of
  genericsmackable, but their structure and effect playback semantics need
  native consumers. They are not automatically particle or destruction IDs.
- Breaking thresholds, fragment resources, physics activation, reset policies,
  sample mappings and particle formats are not recovered by this inventory.
- Layouts outside the exact32-byte smackable layout are explicitly raw previews;
  previews can extend into adjacent allocations and are not structure sizes.
- No original gameplay was executed or measured. No original installation file
  was modified and no runtime code is changed by this probe.
