# Chase acceleration-up coordinate audit — 2026-10-18

The ordinary chase implementation contained a coordinate-space error in its
acceleration-derived up vector. This audit corrects that port error only. It
does not establish that it caused the historical excessive-distance complaint:
eye position, target position, distance stretch and FOV are unchanged.

## Original evidence

All executable exports cited here identify speed.exe SHA-256
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
This is static evidence, not an original runtime trace.

- `chase-camera-native-typed/0x47cdd0.txt`: response components are sampled
  separately from vehicle-camera message +40/+44/+48, then multiplied by 30.
- `chase-camera-native-typed/0x478b70.txt`: the rolling response filter stores
  its average directly at filter+20/+24/+28. It does not rotate that average.
- `chase-camera-native-typed/0x47cf00.txt`: the eye/target branch copies this
  average and transforms the copy using inverse heading (`45ed10`). In contrast,
  instruction `47d1ad` reloads the response-filter pointer from mover+e0.
  `47d1b6`, `47d1c2`, and `47d1cc` multiply its original +20/+24/+28 components
  by parameter packet +10/+14/+18. The third product is added to 1; `47d201`
  clamps the result, `47d25d` normalizes it, and `47d270` retargets mover+94.
  Thus the up-vector response uses world components, not the local eye/target
  response copy.
- `chase-camera-native-typed/0x47d3c0.txt`: mover+94 filtered X/Y are copied to
  the final up vector and its Z is explicitly set to 1 before `6cf0a0`.
  Unlike eye and target, this vector is not transformed by the heading frame.
- The already recovered `472740` mapping is camera-world =
  `(physics.z, -physics.x, physics.y)`, documented in
  `chase-camera-native-evidence.md`. The host uses physics/world-Y-up coordinates,
  so this mapping must precede the native per-axis weights, and its inverse must
  follow the final native up construction.
- `chase-camera-attributes.json`, BMW inherited close profile, field +6c:
  both stored rows are 1. The ordinary single-player row0 therefore enables this
  branch. The flag is loaded as `ChaseProfile.acceleration_up` by
  `crates/nfsmw-drive/src/camera_profile.rs`.

## Rust correction

`crates/nfsmw-drive/src/native_chase.rs` previously weighted `local`, which was
the heading-relative response used for eye/target, then treated that result as
native world up. This made identical world acceleration produce a different
world up-vector solely because vehicle heading changed.

The corrected branch converts the unchanged host-world response average to
`(average.z, -average.x, average.y)` before applying original packet weights.
The existing clamp, normalization, cubic filter, final native Z=1 assignment,
and inverse conversion are retained. Eye/target still use their existing local
response. No camera tuning constants or vehicle systems were changed.

## Validation and limits

- `cargo test -p nfsmw-drive --offline native_chase -- --nocapture`: 4 passed,
  0 failed, including the new `acceleration_up_uses_world_response_independent_of_heading`.
- The new test checks positive and negative host-X response and positive host-Z
  response against independently specified native expected vectors, across four
  orthogonal headings. Anisotropic test-only weights expose wrong axis mapping
  as well as erroneous heading dependence; they are not original profile values.
- `cargo fmt --all -- --check`: passed without formatting edits.

This correction affects orientation and therefore possible apparent framing,
but not camera distance. Original terrain/banking, procedural motion, events,
render-pose integration, and matched video parity remain separate open questions.
The parent investigation owns GPU/scene validation and final regression results.
