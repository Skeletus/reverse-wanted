# Environmental effects and audio

See [attribute evidence](attributes/README.md) and
[effect follow-up](attributes/EFFECT-AUDIO-FOLLOWUP.md). The original cone inherits
material-dependent references named cone_hit_car, cone_hit_world and crate_hit_world.
Their classEBCEE74C is **Effects**, not proof that every record is an audio event.
The earlier audio-only interpretation was corrected during investigation.

Effects reference FBFFB107 records containing arrays of numeric resource IDs.
Native4c3e80 selects an array member and resolves it through a registry;3b502 is
the observed registration chunk. IDs are not proven ABK sample indices. In
particular cone-world IDs173..178 exceed the inspected171-sample collision bank.

Thirteen IG_GLOBAL ABK headers were inspected. Exact effect→registry→sample/emitter
mapping, gain/range, material triggering, positional mixing and retrigger policy
remain unresolved. These resources are not played by the new runtime. Existing
BMW engine, tire, transmission and shift audio code is unchanged.

There is no generic particle substitute. Original emitter interpretation and a
bounded environmental particle rendering path remain required for C acceptance.
