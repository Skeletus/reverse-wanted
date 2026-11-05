# M6.3 implementation dependencies and pre-change audit

2026-10-31, `feature/rockport-engine`. The initial checkout contained uncommitted
M6.2 collision, frontal-impact, tunnel, runtime and editor work. It is retained.
The original installation is an input only.

## Gates

1. A: recover original placement -> archetype -> physical/effect configuration;
   retain unknown classifications rather than guessing from visual names.
2. B: admit only the verified set, hand off original draws without duplication,
   then implement shared runtime motion and deterministic contact handling.
3. C: recover per-archetype transitions and dependencies before enabling
   breakage, effects, cleanup and restoration.

No phase is accepted merely because a data structure or synthetic test exists.

## Integration audit

| Area | Existing implementation | Required dependency |
|---|---|---|
| Scenery | `nfsmw-formats/src/scenery.rs`: bounded 72-byte models, 64-byte placements, original affine matrices | Retain currently unused metadata and recover consumers |
| Original draws | `rockport-assets/src/sector.rs`: transforms vertices at load; renderer batches by scene/material/tile | Separate verified movable submissions before batching; preserve placement identity |
| Physical world | M6.2 immutable `CollisionWorld` sector sets, original CARP material/owner IDs, swept body queries | Prove prop proxy ownership; never subtract guessed nearby static triangles |
| Ground | M6.1 contact query and original strips | Retain valid support and distinguish absent residency from falling |
| Vehicle | `Drive::step` invokes native vehicle integrator at 120 Hz | Shared coupling boundary without changing handling parameters or force equations |
| Streaming | GPU-ready publication in `rockport-world/src/streaming.rs` | Stable placement identity and explicit admission/removal, bounded moved-body ownership |
| Play | Isolated session Bevy world, pause debt clear, neutral Step, Stop drops driver | Temporary prop state owned by runtime, never by document |
| Authored entities | Versioned components, persistent UUIDs; shared project preparation | Validate archetype references and unsupported configurations |
| Audio | Engine/skid/shift/transmission mixer | Environmental event mapping and bounded once-per-event delivery |
| Particles | No environmental particle API found in audited renderer | Decode resources and establish render path before claiming support |
| Inspection | Read-only collision snapshots and editor overlays | Similar prop snapshots once runtime state exists |

Render and collision coordinate systems differ; neither a mesh name nor spatial
proximity proves a valid scenery/proxy join. The previous disk `co` census found
zero nonempty records; that does not prove runtime props lack collision.

## Regression baseline

Fresh ordinary workspace tests, installed-asset tests (`NFS_MW_ROOT` set to the
original installation), and `cargo clippy --workspace --all-targets -- -D warnings`
completed successfully before runtime changes. Full logs are in `validation/`.
`cargo fmt --all -- --check` reports existing formatting differences, retained in
`validation/baseline-format.log`; unrelated code is not reformatted to hide them.

Existing matched frontal-impact captures and no-contact comparisons remain under
`analysis/m6.2/frontal-impact-stability/`; they are historical evidence, not new
M6.3 captures. Fresh original-game parity measurements remain necessary.
