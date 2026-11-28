# M6.3 — original environmental props

Work on `feature/rockport-engine`, 2026-10-31. Original installation remains
read-only; pre-existing M6.2/frontal-impact work is retained.

The accepted movable subset is traffic cones and unit-scale roadside pylons, including the manually accepted lightweight vehicle-unaffected response. The storefront destruction/effects increment and its separate acceptance boundary are tracked in [M6.3C destruction-effects](destruction-effects/README.md). Matched original-game trajectory and audiovisual parity remain unproven.

- [Performance measurements and spatial audio](PERFORMANCE-AND-SPATIAL-AUDIO.md)
- [Inventory and supported boundary](PROP-INVENTORY.md)
- [Executable evidence](REVERSE-ENGINEERING.md)
- [Motion/contact implementation](DYNAMIC-PHYSICS.md)
- [Destruction boundary](DESTRUCTION.md)
- [Effect/audio investigation](AUDIO-EFFECTS.md)
- [Streaming and reset](STREAMING-LIFECYCLE.md)
- [Validation and manual testing](VALIDATION.md)
- [Remaining gaps](FIDELITY-GAPS.md)
- [Pre-change audit and dependencies](IMPLEMENTATION-MAP.md)
- [Authored prop workflow](AUTHORED-PROPS.md)
- [Lightweight-prop impact stability correction](lightweight-prop-impact-stability/README.md)

## Independent acceptance

| Phase | Status | Boundary |
|---|---|---|
| M6.3A | Met for the explicitly supported movable subset | Exact original identities, placements, box shapes, attribute inheritance and movable registration are recovered for 145 cones and 139 unit-scale pylons. This does not classify every city object. |
| M6.3B | Accepted lightweight correction for the declared subset | The user manually accepted cone/pylon response. Native contact parity outside that subset remains unclaimed. |
| M6.3C | See current increment validation | One original storefront archetype now has sequence-driven fragments, original shatter audio and fragment-triggered particles; scope, executed scenarios and remaining acceptance limits are in destruction-effects/VALIDATION.md. |

Numerical host tests do not establish original-game trajectory parity. Effect support is claimed only where the original resource mapping, decoded playback and runtime dispatch are implemented and validated.

The installed census contains 13,484 original physical registrations and 77,783
scenery placements. All physical registrations resolve through original scenery
handles, without nearest-neighbor substitution. The cone attribute collection
binds 145 traffic cones and 149 roadside pylons. The runtime admits 145 cones and 139
unit-scale pylons; ten scaled pylons remain visually unchanged and diagnosed.
These 284 are the supported catalog population, not a claim that 284 bodies are
simultaneously resident or were individually driven into.

No third-party physics engine, BMW handling retuning, replacement meshes, or
generic effects have been introduced. New contact/sleep policy is explicitly
provisional even where original mass, shape, gravity and placement are recovered.

[Roadside trees, poles, lamps and cables](thin-props/NATIVE-BEHAVIOR.md) · [Validation](thin-props/VALIDATION.md)
