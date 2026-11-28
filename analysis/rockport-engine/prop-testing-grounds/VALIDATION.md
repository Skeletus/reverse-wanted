# Validation

The installed integration test generated the gallery from the installed game, loaded the Testing Grounds project through shared editor and standalone preparation, and confirmed exactly two support triangles, no Rockport streaming, and authored IDs for all resident props. It advanced the existing BMW simulation until a cone produced a solver-reported impact, reset the BMW to its original pose, saved and reopened the scene, and prepared the reopened document.

This command reruns the test and prints the sampled catalog.

```powershell
$env:NFS_MW_ROOT = 'D:\NFS MW\Need for Speed Most Wanted 2005'
cargo test -p rockport-runtime --test testing_grounds -- --ignored --nocapture
```

The integration test admits CPU-prepared renderer updates by ID. It covers physics and scene resource separation at the CPU boundary. GPU rendering, actual audio-device output, repeated live editor switching, and the complete impact-speed envelope require the manual walkthrough in [README.md](README.md).

The focused installed regressions passed for authored CARP wall contact and lifecycle, authored prop admission, and original cone and pylon impact and restoration. The original-world storefront diagnostic at 60 km/h produced one source contact, six fragment loads, hidden intact geometry, and resolved particle batches. Its static triangle count stayed at 17,186. See [storefront evidence](original-storefront-60-kmh.json).

The workspace formatting check reports pre-existing differences, including module order in `nfsmw-formats/src/lib.rs`. The new Rust modules and the catalog passed a targeted rustfmt check. `git diff --check` passed.

The workspace build completed. The built standalone executable accepted a Testing Grounds project with an authored cone and reported zero session acknowledgements. The built editor started and streamed Rockport sectors. Its window was absent from the interactive desktop session used for UI automation, so the live scene-switch and viewport checks remain manual.

The final workspace test run with installed assets and `--include-ignored` passed 433 tests. This includes the bit-preserving no-contact vehicle regressions and the session driver release test. The first incremental workspace test attempt hit unresolved linker symbols. The successful run used `CARGO_INCREMENTAL=0`.
Workspace Clippy passed for all targets.
