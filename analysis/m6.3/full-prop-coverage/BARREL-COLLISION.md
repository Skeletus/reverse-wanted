# Barrel collision selection recovery

## Observations from the installed executable

Target SHA-256 remains `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. This pass reuses matching assembly exports; it does not claim new native runtime observations.

- `analysis/m6.2/native/contact/0x672050.txt`: immediate children are records at `resource+0x10+(signed16(root+0x1e)+i)*0x30`, count unsigned byte `root+0x16`. It tries those records once, then the selected root only when no child succeeded. It does **not** recursively traverse all descendants.
- `analysis/m6.2/native/world/0x66a890.txt`, instructions `66aa28..66aa53`: a child call with flag `0x20` returns false before primitive/extra-geometry registration. `66aaff..66ab46` requires flags `0x0e` for primitive callback; flag `0x10` separately dispatches extra geometry.
- `analysis/m6.2/native/body/0x6a6e30.txt`: failed `672050` causes a box from body half-extents, zero local translation, identity orientation, runtime flags 7, except the separately tested sphere body-spec identity. The compared literal at VA899ca8 is `SPHERE`; the installed smackable body spec +b0/+b4 is zero, and the adapter validates those original zero words, so it does not select that sphere identity. Root owner dimensions and collision-centered source transform are established by `688660` and `66b520` in native-owner evidence.
- `analysis/m6.2/native/bmw-shapes/0x6a6da0.txt`: raw flags 2/4/8 map to runtime 1/2/4; raw 1 maps to exclusion bit8. Raw `0x40` registers a box. `699ea0` adds rigid-body spec padding; the barrel adapter validates all three padding scalars are zero.

## Consequence for intact barrels

Water collision `af11a480` has one immediate child (effect marker `cb4cfaf6`) with flags `0x60`. Crash collision `d52d2ff3` has three immediate children, all `0x60`: the effect marker, body fragment `863c2522`, and lid `8395a1c1`. All are rejected in child mode. Both roots have flags `0x40`, so neither primitive nor extra geometry is registered for the root itself. The native bounds fallback therefore applies to the intact body. Treating crash grandchildren as intact colliders would contradict this selection path.

Renderer-space half extents and source-local centers:

| Resource | Half extents | Center |
|---|---|---|
| af11a480 | [.598, .764, .598] | [0, .764, 0] |
| d52d2ff3 | [.741, .995, .741] | [0, .969, 0] |

The original mass, inertia multipliers, pin/release scalar and response flag are independent of this collider fallback. No cone profile is substituted.

## Detached crash fragments

Once the sequence selects a marker as a new body root, its own immediate children become candidates. Body marker `863c2522` selects rows 4,5,6; lid marker `8395a1c1` selects rows 7,8. `barrel_fragment_boxes` exposes the decoded child translations relative to the new collision-centered body, native quaternions, extents, exact source indices and separate world/dynamic bits:

| Record | Flags | Runtime channels | Extra geometry |
|---|---|---|---|
| 4 | 44 | dynamic | no |
| 5 | 44 | dynamic | no |
| 6 | 56 | world + dynamic | yes |
| 7 | 44 | dynamic | no |
| 8 | 52 | world | yes |

## Extra point lists resolved

The previous description of the tail as unknown convex geometry was too broad. Existing matching evidence in `analysis/m6/road-transition-contact-fix/native/0x66a730.txt`, `0x697120.txt`, `0x696b40.txt`, and `0x6ba510.txt` establishes the same separate terrain-point path already used for the BMW. The tail starts with a list count and 16-byte header; each list has its own 16-byte header followed by float4 XYZ points. Child byte+17 selects a list. Crash has two: 13 points selected by row6 and seven by row8. For CHILD registration, `66a890` passes these coordinates directly without the child pose; they already use the selected body center as origin. Transforming them a second time would be wrong. `barrel_fragment_ground_points` validates complete bounds, zero disk pointer fields, finite coordinates and the exact selected list indices. The installed smackable body spec byte+ff is zero; `analysis/m6.2/native/contact/0x6bb4d0.txt` selects `6ba510` for that value, and the asset gate now preserves it. Native traversal ordering, activation gates and actual trajectory parity remain separate limitations.

## Quantized quaternion handling

`66a890` scales raw quaternion shorts by 1/32767. `5ca910` forms its matrix without normalization. `rotation_native` therefore retains that decoded quaternion after a narrow validity check; it no longer normalizes it in the asset adapter. Host primitive solvers may still construct orthonormal frames, which is a numerical approximation and not native bit parity. Water has no fragment hierarchy in the inspected source; hierarchy failure is handled by the recovered sequence guard rather than fabricating fragments.
