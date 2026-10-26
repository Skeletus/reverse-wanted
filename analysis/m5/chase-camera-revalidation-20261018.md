# M5 chase camera audit and revalidation — 2026-10-18

Subsequent user-requested height/pitch refinement:
[close framing adjustment and comparisons](camera-height-refinement.md).
The results below describe the state before that isolated host preference.

The requested reconstruction already existed in this workspace. This pass reuses
its recording analysis and source-bound exports, audits the active implementation,
and corrects one additional original-algorithm port error. It does not claim that
all six phases or original-game visual parity are complete.

## Deliverable index

1. [Recording analysis and timestamped specification](chase-camera-video/README.md)
   and [independent visual review](chase-camera-reference-review-20261018.md).
2. [Original subsystem evidence, addresses and structures](chase-camera-native-evidence.md).
3. [Cadence, projection and selector chains](chase-camera-cadence-report.md),
   [installed projection patch](chase-camera-widescreen-evidence.md), and
   [raw response constants](chase-camera-native-parameters.json).
4. [Prior-camera audit and reconstruction coverage](chase-camera-pass.md).
5. Distance diagnosis below, separating the historical defect from current gaps.
6. Active code: `crates/nfsmw-drive/src/native_chase.rs`, `camera_profile.rs`,
   `drive.rs`; projection: `crates/nfsmw-render/src/chase_projection.rs`.
7. [Fresh comparison measurements](chase-camera-revalidation-20261018-comparison/camera-comparison.json)
   and [this correction's before/after](chase-camera-revalidation-20261018-comparison/up-space-before-after.jpg).
8. [New world-response correction and test evidence](chase-camera-up-space-audit-20261018.md).
9. Remaining gaps are listed below; no guessed camera constants were introduced.

## Reference specification before the correction

The 1280x720 recording shows lower-middle rear framing, large initial stationary
framing, launch shrinkage, changing side visibility through corners, and recovery
toward rear framing. Relevant intervals: 27–35 s launch; 31.9–34.1 s gear changes;
37–43 s corner/braking/recovery; 54–60 s alternating side views; 68–71 s road grade;
123–136 s high speed; 150–154 and 161–165 s gentle bends; 275–280 s stop/recovery.
At 27/31/130 s manually annotated visible widths are respectively 29.69%, 23.13%,
and 23.59% of screen width. Initial framing is bottom-clipped. These observations
do not imply a monotonic speed zoom, exact FOV, exact boom distance, or an isolated
drift/steering-input response. There is no clean constant-speed, settled idle,
sustained drift or reset sequence established in the supplied recording.

## Excessive distance: what is actually established

The historical defect is documented in `analysis/m3/ACCEPTANCE.md`, second manual
follow-up: exponential smoothing of absolute eye and target coordinates introduced
roughly speed/5.5 additional lag (about 5.3 units at 105 km/h). Vehicle displacement
transport fixed that before the preserved M5 baseline. The baseline still used
host-fitted 5.8–6.25 distance, height 2.05, target height 1.35/look-ahead 2, and 50°
vertical FOV. It must not be called the original algorithm or the unfixed bug.

The active native path filters relative offsets and adds the current anchor;
there is no absolute-world-position low-pass filter in this ordinary path.
Original distance stretch is separately recovered at `47ce80`, using the table
`8ee0cc` and transmission-derived reference speed. Projection is a separate
source of apparent scale: the installed Scaling1 patch changes the projection
without changing the boom. Existing controlled close tests report 4.700 m at rest
and 5.496 m at imposed 350 km/h. Recording-compatible full-mesh widths were about
401 and 300 px, while the original visible bounds are approximately 380 px at
startup and 302 px at HUD338. Different metrics, road, body pose and histories
prevent treating those close numbers as calibration or parity.

This pass found a different, confirmed error: acceleration-up used heading-local
response even though `47d1ad..47d1cc` rereads world response. The fix converts host
world average to native `(z,-x,y)` before applying original weights. It changes
orientation only; eye, target, distance and FOV equations are untouched. It is
not a newly demonstrated cause of excessive boom distance. Any remaining user-
observed pullback requires matched current recordings to distinguish transients,
projection, body-pose correspondence and missing event behavior.

## Fresh executable checks and environment boundary

REA opened the installed x86 PE and confirmed SHA-256
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`, then closed it.
The installed attributes still hash to
`3d0362f2c052b2f93576852f504cb7806b14eefbf83b8531d45dc1d430ec6337`.
No GUI Ghidra instance was available. The existing bounded Ghidra 12.1.4 runner
exported `470fe0`, `47c6f0`, then immediate dependencies `47c250`, `468af0`, `470bf0`
using `-noanalysis` and explicit seeds. See `chase-camera-environment-revalidation-20261018/`
and `chase-camera-environment-dependencies-20261018/`. The PE was not patched.

`47c6f0` calls `47c250`, bounds its correction loop with 0x10 at `47c735`, retains
state at object+68/+6c/+70..78, and calls `468af0` to rebuild the view after a
correction. `47c250` traverses a list rooted at `911050`, queries object virtual
slots +04/+10, transforms coordinates, and evaluates a fourth-power rounded
volume expression. These are object-list and volume dependencies, not evidence
that a generic terrain ray supplies the same semantics. `468af0` constructs a
look-at, transforms the target, adjusts two coordinates using depth and supplied
coefficients, then reconstructs the view. `470fe0 -> 470bf0` also depends on native
spatial queries. Decompiled stack-variable signatures remain imperfect; assembly
is authoritative. This bounded trace does not justify replacing those inputs
with arbitrary host triangles or enabling a partial native correction in play.

## Audit classification and remaining work

| Class | Active behavior |
|---|---|
| Source-backed ordinary kernels | Asset profiles, executable response keys, cubic interpolation/order, velocity/forward heading blend, speed derivative, five-sample response, distance stretch, native angle and primary-view projection |
| Partially reconstructed | Camera scheduling, initialization/reset, recording projection compatibility; original overload/events/full preference manager not reproduced |
| Host adapters | Simulation pose and render-body correspondence, existing mesh obstruction guard, platform axes/depth conversion |
| Explicit hardcoded boundaries | Event distance scale 1; reset sentinel dt>=1; obstruction margin/shortening inherited from host |
| Missing | Native object/terrain query semantics, scene banking, procedural motion, impact/transient states, full mode transitions, exact render interpolation |

Matching source kernels is not original runtime validation. Original/Rust scenes,
input times and trajectories remain unaligned; road perspective and vertical
framing differ. Synthetic lateral motion is not proof of a matching native drift.
The braking fixture eventually reverses, so its entire endpoint cannot represent
braking-only response. No manual original-game drive was performed in this pass.

Only `native_chase.rs` was modified in the Rust source tree during this pass.
Vehicle physics, transmission, audio, assets, HUD and streaming bounds were not
edited. The workspace has no Git metadata, so no Git diff/commit is available.

## Completed validation

- `cargo test --workspace`: 226 passed, zero failed; installed-asset tests are
  intentionally ignored in that invocation. Log: `chase-camera-revalidation-20261018-final-tests.log`.
- With `NFS_MW_ROOT` set to the supplied installation, `cargo test -p nfsmw-drive
  -- --ignored`: 29 passed, zero failed. Log: `chase-camera-revalidation-20261018-assets-configured.log`.
  The first invocation omitted the required environment variable and failed;
  its separate `...-assets.log` is retained, not presented as a product regression.
- Strict all-target workspace Clippy, formatting check, and playable build pass.
- Fresh recording-compatible camera diagnostics completed successfully:
  14 scenarios, 182 GPU frames, 91 same-body active/previous-host pairs, and
  21,868 trace rows. Output: `chase-camera-revalidation-20261018-gpu/`.
- `compare_m5_camera_motion.py` confirms all 41 non-projection CSV columns remain
  identical to `chase-camera-recording-current/camera.csv`; see
  [motion regression](chase-camera-revalidation-20261018-motion.json). These include
  vehicle/body/suspension state, eye/target, boom, gear/RPM and guard outcomes.
  This CSV schema does not contain the up vector; the targeted regression and
  per-capture camera metadata cover that changed signal. Screen bounds may change.
- The default-mode original-world self-test completed with seven captures on
  AMD Radeon Vega 8 / Vulkan: initial, acceleration, braking, steering,
  handbrake, reverse and reset. Output: `chase-camera-revalidation-20261018-world/`.
  Acceleration and steering images were visually inspected. Rendering is intact;
  this is a scripted capture check, not a manual playtest or temporal jitter proof.
- Fresh original/Rust images pair original 27/31/130 s with stationary,
  launch and imposed high-speed fixtures. High-speed comparison and launch
  host/native comparison were visually inspected. The former still shows a
  vertical placement difference; the latter shows that a shorter boom need not
  produce a larger image when projection differs. No alignment/scale parity claim.

Reproduce from the workspace root:

```powershell
$env:NFS_MW_ROOT = 'D:\NFS MW\Need for Speed Most Wanted 2005'
cargo test --workspace
cargo test -p nfsmw-drive -- --ignored
cargo clippy --workspace --all-targets -- -D warnings
cargo build -p nfsmw-drive
.\target\debug\nfsmw-drive.exe --game-root $env:NFS_MW_ROOT --no-audio --camera-projection recording --camera-gpu-captures analysis/m5/camera-next-gpu
.\target\debug\nfsmw-drive.exe --game-root $env:NFS_MW_ROOT --no-audio --self-test --capture-dir analysis/m5/camera-next-world
```

The reconstruction remains partial at the explicitly listed environment, event,
transition and render-pose boundaries. Fully synchronized original gameplay
validation and a measured temporal-jitter/lag comparison are outstanding.
