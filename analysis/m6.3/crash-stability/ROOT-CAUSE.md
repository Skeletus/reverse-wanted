# Crash and stability root causes

Two renderer errors reproduce process termination. Both return an application error with Windows status `0x00000001`. The captured runs contain finite simulation state and no Rust panic, access violation, device-loss error or out-of-memory error.

## Tilted movable props

The real traffic cone in sector 474, scene 434, instance 30, registration 212886320 reproduces the failure at a 250 km/h launch. It receives a positive solver impulse at tick zero and moves 77.50 m over the recorded simulation. The legacy executable renders its initial state, then exits when validating an impact frame.

The runtime computes the visual delta as `current_body_pose * translate(-local_center) * inverse(original_pose)`. A general four-dimensional inverse of this cone's finite rigid source matrix rounds its homogeneous component to `1.0000001`. The renderer requires an affine matrix with an exact final row of `[0, 0, 0, 1]` and rejects the delta. Before contact, the runtime publishes exact identity, explaining why this placement can render successfully and fail only when struck.

The installed-placement audit checks 2,147 admitted prop registrations. The legacy composition violates the affine contract for 73 placements, including four traffic cones and four Rockport pylons. The affine composition produces zero invalid transforms for the same inputs. This depends on original placement orientation.

The correction uses `Affine3A` to invert the source placement and converts the result back to `Mat4`. It also corrects the cached source inverse used by fragments. The renderer retains its structural validation. A regression test contains the actual sector 474 matrix and exercises admission, impact recording and render-update publication.

Evidence is in `resumed/cone474-legacy-exit.txt`, `resumed/cone474-legacy-captures`, `resumed/transform-audit`, `resumed/transform-audit-fresh`, and `resumed/cone474-fixed-first-captures`. The first fresh corrected executable completed the same nine-frame impact capture with status zero.

All 360 serialized physics tick records are identical between the legacy failing capture and that corrected run. The legacy renderer produced only the initial image, while the corrected renderer produced all nine images. This separates the visual transform defect from the unchanged BMW/prop trajectory and contact data.

## Mixed effect textures

Glass and water each reference three installed particle textures and share smoke, yielding five distinct keys. The renderer retained a three-texture limit for both a frame and its persistent particle cache. The deterministic installed-asset probe produces five batches with 42 active particles at tick 12. The legacy executable exits with `environment particle frame exceeds bounded glass budget`.

The corrected renderer admits all five installed keys. Its vertex/index limits and material checks continue to apply. The first fresh corrected probe rendered all mixed checkpoints and exited normally. The persistent cache correction also covers sequential glass and water effects in one renderer.

Evidence is in `legacy-exit.txt`, `mixed-legacy`, `resumed/mixed-fixed` and `resumed/mixed-fixed-captures`. The mixed effect probe isolates the render transport from collision and streaming work.

## Investigation of other causes

Broadphase work, narrowphase hits, contacts, impulses, awake bodies, rejected states, fragments and particles are traced. The original cone/pylon matrix and controlled dense rows complete without a numerical failure. No collision-processing or solver correction is justified by these reproductions. The fixes apply to visual resource admission and affine transform construction.

Windows events queried during the initial investigation included an October 31 editor `RADAR_PRE_LEAK_64` diagnostic. It contains no impact identity or exception evidence tying it to these exits. The native dump directory contained no matching engine dump. A normal error return does not generate an exception dump. Memory growth, callback failure and native resource lifetime faults remain separate concerns for the stress measurements.

## Repeated resident-sector decoding in the editor

The cold Testing Grounds editor exposed a separate CPU stall. `LayerVisuals::update` called `entity_scene` before checking whether the entity already had a resident GPU instance. Expanded catalog entries load their representative sector lazily, so every frame reopened and decoded the same sectors for already resident objects. The investigator stopped the baseline after more than six minutes. Its retained trace contains 409 sector loads, accounting for 161.74 seconds inside sector loading alone.

`LayerVisuals` now retains the draw ID and payload size together. Unchanged resident instances are charged to the same 64 MiB budget without reopening the source. Document revisions and visibility eviction still release ownership. The regression test makes the source unavailable after admission and verifies ten unchanged frames, visibility hysteresis, and revision invalidation.

The first corrected cold editor run completed its entire 432-frame lifecycle smoke in about 38 seconds and performed 24 sector loads across actual admissions and revisions. Evidence is in `retries-2026-11-10/editor-grounds/ABORTED.json` and `final-2026-11-10/editor-grounds/DECODE-COUNTS.json`. The compressed baseline trace is checksum verified. This was a progressing CPU/IO stall, rather than a panic or synchronization deadlock.

## Missing rigid-body floor in Testing Grounds

Raw trajectory review found another defect despite successful process exits. After eight seconds a cone reached y=-404.01 m, with vertical velocity -102.48 m/s and zero prop/world contacts. The authored floor was present in suspension queries but absent from the rigid-body static geometry used by movable props and fragments.

The Testing Grounds world now registers its existing two floor triangles with the existing body solver as well as wheel support. This uses the same geometry already rendered by the scene. The installed-asset regression requires actual cone/floor contact after impact and verifies that the body remains above the floor. Dense row acceptance also rejects a cone or pylon falling through the surface. Earlier floor-free Testing Grounds runs are retained as diagnostic evidence and superseded for physical acceptance.
