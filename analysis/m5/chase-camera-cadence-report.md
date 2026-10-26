# Chase camera cadence and projection consumer

Recovered 2026-10-17 through bounded standalone Ghidra and decoded assembly.
Target `D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe`, SHA256
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
No original-game process or measured original frame cadence was observed in this
pass. No default Ghidra whole-program analysis was enabled. Each run used its own
temporary project and the existing `tools/run_m5_ghidra.py` seed exporter.

## Verified camera dispatch and time source

The chase mover is **not dispatched once per 120-Hz Rust physics substep by the
original chain**. Static code establishes the following original relationship:

```text
initialization call at 666104 (argument 3c888889 = f32 1/60 s)
  -> 6484e0, create global 9203b0 once
      -> 6482d0, store constructor interval at scheduler+20

outer update 663d30
  -> 642e60(global 9203b0, flag)
      -> 6277d0, read current integer clock sample
      -> derive elapsed / interval + fractional remainder
      -> truncate to requested tick count N
      -> 642db0(N), dispatch scheduler ticks and 8 phase slots
      -> return N * interval (aggregate duration)
  -> 64a680(aggregate duration), call at 663e07
      -> 480e40(duration), camera AI/controller state pass
      -> 480c10(duration)
          -> 47c880(duration), active mover per View
              -> mover.vtable+8(duration)
                  -> chase 47d3c0(duration), vtable 894cc8
          -> 64c2d0(duration), separate pass (not recovered here)
```

`470890` initializes the base mover and registers it through `502980`, which
inserts mover+4 into the intrusive list at View+44. `47c880` walks the first mover
of each View list (`919624`, stride `70`, through `91a034`), obtains mover=node−4,
and calls vtable+8 at `47c8af`, pushing the incoming duration unchanged. This
is an actual decoded update dispatch, unlike a position-collection routine or
an unverified pointer match.

`480e40` first reconciles camera-AI instances against player/view identifiers,
then calls `479de0(duration)` on each entry of `911300`/`911308`. The subsequent
`47c880` mover pass uses the same camera duration. See the separate native-camera
ledger for Director and chase-mover behavior; this report does not equate the AI
object's destructor-only vtable with the chase update function.

### Scheduler details and limits

| Evidence | Verified behavior | Remaining limit |
|---|---|---|
| `6660ff..666104`, `6484e0`, `6482d0` | Startup passes f32 `3c888889` (about 0.0166666675 s); constructor stores it at object+20. | Later writes to this runtime interval are not exhaustively excluded. |
| `6277d0`, `642e60` | Normal clock source is integer global `925b14`; another state uses `735840` / `6e8de0`. Elapsed is converted using source constant `890984`. Positive elapsed divided by object+20 plus object+1c gives integer N and retained fractional remainder. | Global clock producer and alternate state semantics remain outside this bounded pass. |
| `642db0` | Repeats the scheduler's phase dispatch for requested ticks, then dispatches a final callback pass. There are eight indexed phase slots. Depending on flags/state, executed ticks may be limited to 1, 2 or 6. | The exact vehicle callback membership, per-phase physics dt and all state meanings are not re-recovered here. Do not alter vehicle physics based on this camera investigation. |
| `642e60` after `642db0` | Returns **requested N × interval**, using the caller's original N. The internal dispatch cap does not rewrite that local N. | A long-delay capture is needed to establish actual camera/physics behavior under each original scheduler state. |
| `64a680` | For positive duration and global `92584c==0`, adds duration to `925e9c`; normally sends the accumulator to both camera passes and clears it. Alternate state gates can return before dispatch and retain accumulation. | Gate variables and replay/state semantics are not fully named. |
| `64a680`, nonpositive branch | If global `925e90==3`, calls both passes with f32 `3c23d70a` (0.01 s); otherwise skips those passes. | Do not label state 3 as normal gameplay without additional state evidence. |

Thus camera work occurs after an outer scheduler update and can receive multiple
60-Hz base intervals at once. The chain does not prescribe one camera update per
physics phase/tick, one per monitor refresh, or a universal measured 60-fps rate.
At a hypothetical outer cadence of 30 Hz with two scheduler ticks each iteration,
the ordinary camera would receive about 1/30 s once per iteration. This is an
**inference/example from the code**, not an observed original recording cadence.
The supplied 30-fps video establishes only capture cadence.

## Projection: native FOV angle has independent X/Y consumption

`6cf400` is the projection consumer. It takes a View, reads the current Camera at
View+40, copies its view matrix with `444fe0`, and builds the projection at
destination+40. It reads the angle word at Camera+c4. Assembly is authoritative
for angle operands: the untyped decompiler omits some x87-to-conversion inputs.

1. Compute target ratio `f32(integer(Target+18) / integer(Target+14))`, Target
   from View+60 (`6cf4ed..6cf4f6`).
2. For View IDs **1, 2, 4, 5**, multiply by original constant `8af994`, raw
   `3f933333`, f32 **1.15**, then store the ratio as f32 (`6cf4fa..6cf515`).
   Other view IDs follow different branches; IDs 8/9 use a separate fixed ratio.
3. Horizontal half-angle word = trunc(Camera+c4 × 0.5), `6cf52b..6cf540`.
4. Compute `sin` using `45db30`, store its result as f32, compute `cos` using
   `45dbf0`, and derive cotangent. Write X scale at destination+40 (`6cf5d4`).
5. Vertical half-angle word = trunc(Camera+c4 × stored ratio × 0.5),
   `6cf55b..6cf57e`; derive cotangent similarly and write its negative at
   destination+54 (`6cf5f2`).
6. Original depth coefficients are far/(far−near), −near×that factor,
   with positive forward Z. This renderer's RH/Y-up convention requires an
   explicit sign/convention adaptation; it does not change the X/Y magnitudes.

`45db30` uses a polynomial with source f32 constants and range folding, and
`45dbf0` adds `4000` (quarter turn) before calling that same polynomial. Constants
are preserved in `chase-camera-cadence-trig-constants.json`. `7c4b80` is the
existing recovered truncating x87 integer-conversion helper, not rounding to
nearest. `6be9f0` also consumes the word for a tangent-derived View+c value;
that separate output is not a replacement for the actual matrix scales.

### Width/height data flow

The aspect-member interpretation is supported by original render-target setup:

- `6c06e5` sets primary View1+60 (`9196b0`) to target `93dab8`.
- `6cfbda` retrieves that same target; `6cfbf6` / `6cfbfd` read global dimensions
  `982be4` / `982be8`; `6cfc0b` / `6cfc0e` write them to Target+14 / Target+18.
- The adjacent auxiliary target branch writes **320** to +14 and **240** to +18
  at `6cfc23` / `6cfc2a`. This establishes width then height ordering within the
  renderer's target setup. The display-mode/global producer itself is not
  reconstructed here.

This is not the conventional `vertical = 2*atan(tan(horizontal/2)/aspect)`
conversion. For a 90-degree angle word (`4000`) and 16:9 target, the native branch
produces half-angle words **8192** and **5299**, and a full vertical angle of
**58.216552734375 degrees** after word truncation. The usual tangent conversion
would give about 58.7155 degrees. These values are code-derived diagnostics,
not measurements fitted to the footage.

## Rust projection integration boundary

`crates/nfsmw-render/src/chase_projection.rs` provides the primary View1 matrix
and a vertical-angle diagnostic. The parent camera integration supplies the
recovered angle word and chooses this verified primary-view branch explicitly.
The host's width/height aspect argument replaces original target pointers. Its
RH/Y-up/wgpu depth conversion is documented in that module.

The polynomial retains original f32 constants and explicit sine store. f64
intermediates approximate original x87 extended arithmetic; **bit-exact x87 parity
is not claimed**. Near/far arguments remain the renderer's provided clip values.
Other original view modes, replay projection, obstruction frustum changes and
interpolated-camera presentation remain separate dependencies.

Validation: `cargo test -p nfsmw-render --offline chase_projection -- --nocapture`
passed both tests. One checks source-derived 16:9/4:3 angle words and the
nonstandard independent-axis scale; the other checks host up-direction and
near/far clipping boundaries. Full integration/GPU validation is recorded by the
parent camera pass. No vehicle or suspension source was changed by this work.

## Retained evidence and repeatable recovery

| Export directory | Explicit seeds |
|---|---|
| `chase-camera-cadence-movers` | `470890`, `502980`, `47c880` |
| `chase-camera-cadence-scheduler` | `480c10`, `480e40`, `64a680` |
| `chase-camera-cadence-clock` | `663d30`, `642e60`, `642db0`, `6277d0` |
| `chase-camera-cadence-clock-constructor` | `6482d0`, `6484e0` |
| `chase-camera-cadence-projection` | `6cf400`, `6be9f0`, `45db30`, `45dbf0` |

Each export carries the target SHA, instruction listing, pseudocode and bounded
cross-reference provenance. Associated `.log` files retain headless invocation
results. Re-run each group with `tools/run_m5_ghidra.py`, the listed `0x` seeds,
`--output` matching the directory and a fresh `--project` name. The original
initialization call fragment, target dimension writes and primary target binding
are retained as `chase-camera-cadence-clock-init-assembly.txt`,
`chase-camera-cadence-target-dimensions-assembly.txt`, and
`chase-camera-cadence-primary-target-assembly.txt` respectively.

Raw-pointer, relative-E8 and instruction-pattern searches produced candidates
under `chase-camera-cadence-*.json`; these were used only to select bounded
disassembly/decompilation. A byte match alone is not a decoded cross-reference.
No claim depends on treating a raw candidate as an executed call.

## Follow-up: single-player close-camera attribute row closure

The user confirmed that the supplied recording uses **CLOSE** throughout. This
does not justify selecting whichever attribute row looks closest. The original
ordinary selection path can now be connected through actual View registrations:

| Original evidence | Established role |
|---|---|
| `480e40` | Reconciles owner identifiers 1 and 2 against array `92d87c` and creates separate CameraAI instances for matching owners. |
| `480d20`, instruction `480d5e` | Stores that identifier at CameraAI+8. |
| `484c20`, instructions `484f20..484f3d` | Passes CameraAI+8 into primary chase constructor `481bd0`. Primary chase therefore registers with the corresponding owner View. |
| `484f6d..484f85` | Constructs the auxiliary mover with literal View **3**, type **5**, then vtable `894e48`. This is separate from the owner-ID primary View. |
| `476630`, `476690` | Same type-5/vtable constructor and auxiliary update; update produces the rear-facing camera from the same vehicle-camera state, checks an options flag, and writes its own FOV/clips/pose. Original allocation metadata names `RearViewMirrorCameraMover` at `8952f4`; the Director's unwind registration references that name at `86aa42`. |
| `6cfa10` | Both View1 and View2 mover lists nonempty => global `982b3c=3`. Primary View1 plus auxiliary View3 instead passes through a primary virtual predicate and selects mode 1 or 2. |
| primary vtable `894cc8+24 -> 46afa0` | Reads active chase index at mover+9c and returns true for indices **2, 3, 4, 5, 6**, including CLOSE index 2. |
| `6cfa88..6cfa98` | True primary predicate with primary+mirror selects **mode 1**; false selects mode 2. Primary alone also selects mode 1. |
| `6bf530 -> 4713c0` | Attribute element 1 is chosen only when mode equals **3**; otherwise element **0**. |

The resulting identified ordinary branch is:

```text
single owner 1 + CLOSE index 2 + rear-view mirror View3
  -> primary predicate 46afa0 = true
  -> layout mode 982b3c = 1
  -> camera attribute array element 0
```

Thus **single-player CLOSE with rear-view mirror ⇒ mode 1 ⇒ row 0** is verified
under the identified ordinary branch. View2 is a second owner-primary path in
this construction, not the ordinary rear-view mirror. Mode 3 must not be selected
merely because the source image contains a rear-view mirror. Literal recovered
enum names for the numeric View IDs were not found in this bounded pass; the
roles above follow their actual constructors and consumers. No original runtime
list snapshot was captured, so unrelated replacement movers or injected modules
are not silently excluded.

Retained new exports: `chase-camera-selector-view-layout/0x6cfa10.txt` and
`0x6cfad0.txt`; `chase-camera-selector-mirror/0x476630.txt` and `0x476690.txt`.
These use separate bounded Ghidra projects and carry the same source SHA. Also
retained: `chase-camera-selector-director-mirror-assembly.txt`,
`chase-camera-selector-primary-mode-gate-assembly.txt`,
`chase-camera-selector-mirror-vtable.json` and
`chase-camera-selector-context-tables.json` (raw pointer candidates are not runtime
observations).

The user also subsequently confirmed **WidescreenFix, FixFOV=1,
Scaling=1 (x360)** for the recording. The projection recovered above is the
unmodified `speed.exe` consumer. The recording's injected projection modifications
must be audited separately before claiming matched framing; row 1 is not an
evidence-backed workaround for that difference. No source or camera constants
were changed by this selector follow-up.

## Follow-up: the post-mover pass is a procedural-motion clock

Targeted closure of `480c10 -> 64c2d0` establishes that this dependency is
**not a render-pose interpolator or vehicle-anchor transport routine**. The full
decoded body `64c2d0..64c367` has no calls. It reads/writes two optional scalar
curve channels and their phases; it never reads a Camera, chassis transform,
vehicle velocity, rendered pose, fractional scheduler remainder or scene anchor.

The channels occupy 32-byte records beginning at `925aa0` and `925ac0`:

| Record offset | Consumer-established role |
|---|---|
| `+00..+08` | Vector amplitudes returned by the scalar sampler |
| `+10` | Optional curve descriptor pointer |
| `+14` | Current phase |
| `+18` | Phase duration/divisor |
| `+1c` | Alternating-gate frequency factor |

For ordinary finite values and a valid descriptor, portable behavior of each
active channel in `64c2d0(dt)` is:

```text
phase = phase + dt / divisor
first_time = descriptor.points[0].time
last_time = descriptor.points[descriptor.count - 1].time
if phase < first_time or phase >= last_time:
    descriptor_pointer = null
```

The phase is stored to f32; source comparisons retain an x87 intermediate.
Original NaN behavior, an empty descriptor or a zero divisor are not generalized
by this pseudocode. A future port must retain the original event acquisition and
valid-domain contracts; these channels are not a newly introduced damping policy.

The directly associated small consumer `64c270` first checks the parity of
`trunc(phase * frequency)`. During even intervals, an active descriptor is sampled
through `64bdf0`; other intervals produce zero. That scalar multiplies the three
record amplitudes. `64c420` selects channel 0 for camera/View IDs 1 or 3, channel 1
for ID 2, and applies the resulting vector through matrix transforms and integer
angle rotations. This is consistent with the previously identified procedural
motion path `47bec0`, and the rear-view update `476690` calls `64c420` immediately
before writing its final camera pose through `4700d0`.

The actual caller order remains significant: `480c10` first invokes the mover
updates through `47c880`, which can sample these channels, then advances their
phases through `64c2d0`. No new transform interpolation or transport behavior is
authorized by this routine. The bounded negative conclusion applies to this
dependency; it does **not** establish that the original renderer has no other
interpolation path.

At host rates above the camera update cadence, correctly relating rendered
vehicle state to retained camera state remains a separate presentation-adapter
question. This recovery supplies no evidence for inventing per-render camera
translation by vehicle displacement. Preserve that uncertainty explicitly until
the original presentation consumer or matched runtime capture resolves it.

Retained evidence: `chase-camera-post-mover/0x64c2d0.txt` and
`chase-camera-post-mover-consumers/0x64c270.txt`, `0x64c420.txt`, with associated
headless logs and source SHA. Only these three explicit seeds were decompiled
for this follow-up; `64bdf0` scalar sampling and rotation math were not expanded.
No Rust source or tests were changed by this read-only investigation.
