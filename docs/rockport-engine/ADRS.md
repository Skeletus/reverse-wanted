# Approved architectural decisions

Approved by the user's implementation request; implementation gates remain distinct.

| ADR | Decision | Consequence |
|---|---|---|
| 001 | Most Wanted only | No generic multi-game abstractions. |
| 002 | Preserve physics and renderer | Extract boundaries; retain equations and shaders. |
| 003 | Own Rust editor, shared runtime | Same asset/presentation pipeline. |
| 004 | Bevy ECS only, ordered single-thread schedule | No Bevy engine/rendering migration. |
| 005 | Document independent of ECS | Unknown data survives incomplete runtime support. |
| 006 | UUIDs and original provenance | No persistence of mesh indices or residency IDs. |
| 007 | Original world plus own layers | No original-placement overrides in MVP. |
| 008 | Temporary Play, single viewport | No live editing; Stop preserves authoring. |
| 009 | 120 Hz physics; exact single Step | Preserve existing camera cadence. |
| 010 | Static collider contract only | Clearly nonfunctional until validated integration. |
| 011 | Versioned JSON and opaque payloads | Preserve references and future component data. |
| 012 | Per-file atomic save, manifest last | Partial results explicit; no global transaction. |
| 013 | Separate 60-second recovery, ten sets | Recovery is never silent official save. |
| 014 | Copy migrations, explicit external conflicts | No automatic merge or conversion. |
| 015 | Small original static catalog | No complete browser or external import. |
| 016 | Compiled component/tool extension points | No speculative plugin ABI or scripting. |

Dependency baseline: wgpu 0.19.4, winit 0.29.15, glam 0.27, CPAL 0.16.0,
egui family 0.27.2, bevy_ecs 0.18.1. Compatibility is validated by the isolated
`rockport-integration-probe`, not assumed from declarations alone.
