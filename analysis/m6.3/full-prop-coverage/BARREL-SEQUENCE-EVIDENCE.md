# Barrel action binding follow-up

Target identity remains speed.exe SHA256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. Fresh explicit-seed Ghidra exports are in `barrel-sequence-native/exports`; these are static evidence, not recorded gameplay.

## Native guards narrow the former blockers

`677540` first requires a source hierarchy pointer (+94 in its interface), then calls `66b020` to resolve the source marker. Fresh `66b020` reads the current hierarchy node's child count at +0e and first index at +0f; it searches that range, not every hierarchy branch. Only then does `677540` call `66a6a0` for the target collision marker, `66b670` for attributes and create the fragment owner. `66a6a0` similarly searches the root's immediate child range (+16 count, +1e signed start). Any failed guard returns null. `63b320` returns immediately on a null result, before dispatching a new body or acknowledging source hiding.

Crash root `f56f2900` has root hierarchy word `0102ff00`: two children starting at index one. Therefore the eight-action water-barrel sequence binds exactly lid marker `8395a1c1` -> solid `a0ab5a2a`, attribute `0dcefa6f`, and body marker `863c2522` -> solid `a0ab5a29`, attribute `4617c838`, in that execution order. Other part markers are absent and take native no-op guards. Body action word7 requests whole-source teardown only after successful fragment creation. Missing markers must never hide the whole source.

Water root `193de0f2` has no hierarchy in this global carrier. Within the recovered source hierarchy path, all seven part commands return null and create no fragments; the separate effect command can still execute and the living sequence can finish its three-second action. This does not prove that every alternative native loading path lacks a hierarchy; no substitute crash fragments are supplied.

## Null attribute / word10

Disk action word10 maps through `631a50` and `6254b0` to event +2c. In `63b320` a nonzero +2c selects the alternate packet/factory `998c21c0`, whereas zero creates the normal full Smackable body. It is not an unconditional remove/hide instruction. The marker/attribute construction guards run before this branch. For both known barrel models the null-attribute action's source marker `b91bad39` is absent, so this action safely takes the earlier no-op path. The alternate factory semantics remain unresolved for models that actually bind that marker; they are not required to fabricate a barrel effect.

## Implementation boundary

`BarrelResources` preserves the original sequence entries and uses native immediate-child guards. Per-fragment attributes retain different mass, inertia, response and lifecycle fields. Original meshes/textures are selected by exact solid identity through framed mesh chunks, with no generic fragment replacement. Resource binding alone does not establish collision narrowphase, native effects/audio playback or matched trajectory parity; runtime validation is reported separately.

## Executed integration checks

`cargo test -p rockport-assets destruction -- --include-ignored` passed six resource/visual regression tests, including existing storefronts and both barrel bindings. `cargo test -p rockport-runtime --test m63_barrels -- --ignored --nocapture` passed both installed tests. `BARREL-IMPACTS.json` records 24 force-free actual-BMW/resource scenarios: 5/20/60/120 km/h at centered/lateral/oblique approaches for each barrel. Lower speeds remain pinned; each 60/120 scenario releases once. Crash produces exactly two original fragment uploads per release, Water produces none and retains the source draw. Each released source produces original water particle output (peak 38 rendered quads in this fixture), with no generic effect substitution. Maximum measured BMW yaw rates are 0.22296193 rad/s for Water and 0.12926756 rad/s for Crash across these synthetic cases.

The tests also check original-world pose admission, reset to original fixture pose/pin state, unload/reload hidden-state retention and expiry, and the authored full Testing Grounds workflow (catalog, visual-ready admission, real driving contact, fragment upload count, BMW/target reset and document immutability). The first runtime invocation reached its export but failed because a relative report path resolved under Cargo's crate working directory; the corrected invocation uses an absolute new report path and passed. These are reconstruction tests, not native-game measurements.
