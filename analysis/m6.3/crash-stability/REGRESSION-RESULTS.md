# Regression results

Final accepted logs are in accepted-2026-11-10. They supersede the earlier regression-test type error and all floor-free Testing Grounds results.

| Check | Result |
| --- | --- |
| Fresh workspace tests | 366 passed, zero failed; 91 installed-data tests excluded from the ordinary run |
| Installed-asset tests | All 91 passed with NFS_MW_ROOT configured |
| Strict Clippy | Workspace and all targets, -D warnings, exit zero |
| Formatting | cargo fmt --all -- --check, exit zero |
| Builds | Workspace binaries and examples built successfully with incremental compilation disabled in target/m63-validation |
| Working diff whitespace | git diff --check reports no whitespace errors |

The first build in the old target directory failed with unresolved incremental object symbols. A separate target directory completed a clean build. A later new test had a String/&str fixture mismatch. That test setup was corrected and the entire suite rerun.

## Crash-specific checks

The installed tilted-cone matrix regression verifies an exact affine render row after admission and impact. The complete installed-placement audit checks 2,147 sources, with 73 legacy failures and zero affine failures. The final fresh sector 474 capture renders all nine checkpoints, and its 360 physics records remain identical to the failing legacy simulation.

The installed mixed glass/water probe renders all five texture keys in one renderer. Both captured legacy application errors are corrected in fresh executables.

The resident-visual regression verifies source independence on unchanged frames, the 650 m retention range and resource release on revision. The fresh cold Testing Grounds editor completes Cancel preparation, Play, Pause, 100 exact neutral Steps, Resume and Stop, retaining identical document bytes. The Rockport editor lifecycle smoke also completes.

The installed Testing Grounds cone regression now requires an actual floor contact and a body above the floor after impact. The post-floor dense matrix completes all 42 episodes with no rejected numerical state.

## Driving, collisions and presentation

All existing BMW, transmission, suspension, ground, static-contact and lightweight-prop tests pass. The renderer correction preserves the entire recorded original cone trajectory. Original storefront cases retain their static triangle counts and release six fragments. Sector 749 retains 19,587 support triangles, valid wheel contact and no wall/boundary block during the short roll probe. The editor tunnel-away-revisit capture completes.

The live full-streaming run completes 10,800 frames with vehicle audio, HUD and native camera active. The final authored-scene standalone additionally completes 600 frames and 2,229 fixed ticks, records five vehicle/prop impacts in one tick, 20 prop/world contact samples, two fragments and 76 particles, and exits normally. This exercises the normal project runtime, resident visual updates, real GPU uploads and body-floor collision together.

Audio tests cover finite output, original effects, voice retirement and Master Volume gain/mute behavior. Editor preference persistence and document storage/recovery tests pass. Actual prepared session checks release all ECS identities on Stop.

## Scope

These are automated, scripted and original-placement reproductions in real fresh GPU executables. They do not constitute synchronized original-game parity or exhaustive manual driving through every location. REMAINING-RISKS.md identifies coverage and measurement limits.
