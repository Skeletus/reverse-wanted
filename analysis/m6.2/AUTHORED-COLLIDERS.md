# Authored static colliders

An optional version-1 `rockport.static_collider` component can explicitly reference
one verified original CARP instance. It does not infer collision from a visual.

```json
{
  "version": 1,
  "data": {
    "geometry": "original-carp-instance",
    "sector": 141,
    "instance": 0,
    "origin": [0.0, 0.0, 0.0]
  }
}
```

This is a **schema example**, not a recommended prop or validated placement.
Choose the source instance and its origin from decoded collision evidence. The
entity must also have a version-1 `rockport.transform` with finite `position`
and unit-quaternion `rotation`. A point is transformed as
`position + rotation * (source_point - origin)` in viewer coordinates (Y up).
There is no inferred visual origin, automatic visual-to-collision association,
or scaling. A visual component is optional and independently selected.

Preparation uses included Play layers only. It retains entity UUIDs in contact
provenance, loads source assets read-only, rejects unsupported geometry and
native activation groups, and emits an entity diagnostic when no supported
collider can be produced. The same preparation is intended for editor and
standalone runtime. Ordinary visual-only objects remain noncolliding.

Authored colliders currently participate in **chassis collision only**. They do
not add wheel-ground support or driveable suspension surfaces. Placing a road
mesh with a collider does not create a supported driving platform.

Limits: 64 authored collider instances and 100,000 resulting triangles. Finite
original wall rectangles are tessellated into two faces with high-bit triangle
IDs, matching the streamed world representation. Their two-sided contact policy
is provisional host behavior; the original wall records and transforms are
verified separately. Strip flag8 faces are omitted under the existing recovered
selection rule. The implementation never guesses an activation-table value.

Tests distinguish synthetic transform/contract checks from the ignored installed
sector-141 wall-instance test. The latter checks original decoding, identity and
transformation, not visual alignment or original-executable response parity.
