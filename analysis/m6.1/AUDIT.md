# M6.1 existing ground-contact audit

Recorded before M6.1 source changes. This audit is based on the existing Rust implementation and bounded M5 executable exports, not new original-game measurements. Original installation is read-only. Source line references describe the pre-M6.1 baseline and may move during implementation.

Executable SHA-256: `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.

## Findings and classifications

| Component | Classification | Existing implementation and gap |
|---|---|---|
| Per-wheel detection | Host approximation | `crates/nfsmw-vehicle/src/native_playable.rs:759–774` transforms each physical native anchor, then calls `ground_contact(point, 0.7, 1.5)`. The fixed vertical interval does not use the recovered velocity-dependent query extent. |
| Geometry source | Host approximation | `crates/nfsmw-drive/src/streaming.rs:22–41` converts rendered meshes to triangles, marks names containing `:TRN_` as support, and excludes `:XT_`/`:XS_`. Initial scene construction at `drive.rs:45–62` uses equivalent selection. No recovered native collision mesh is consumed. |
| Spatial acceleration | Host approximation | `crates/nfsmw-vehicle/src/lib.rs:32,70–140` uses an 8 m XZ hash grid and immutable sector views. This is not a recovered native spatial structure. |
| Road elevation | Host approximation using real render geometry | `lib.rs:235–278` selects the highest XZ-containing support triangle within the vertical interval. It rejects triangles whose absolute normal Y is below .6. It handles sloped render surfaces, but not native contact selection, vertical curb walls, or native material provenance. |
| Normal construction | Recovered original algebra with approximate geometry input | `native_suspension.rs:169–191` ports `00402690`: cross product, upward orientation, Y cap .9999 without renormalization. Preserve this behavior. |
| Contact point | Partially reconstructed | `lib.rs:268–272` stores selected triangle vertex zero for native signed-plane distance. It is not the actual wheel/plane intersection. `native_diagnostics.rs` labels this plane anchor `contact_point`; this must be explicit when interpreting telemetry. |
| Contact distance and retention | Recovered algebra, incomplete caller/query context | `native_suspension.rs:230–265` preserves `00789cc0` distance sign, missing distance -1, and optional prior-plane fallback. Native query flags, full triangle record, material changes and selection context remain outside the adapter. See retention caveat below. |
| Compression and travel | Recovered original kernel | `native_suspension.rs:282–325` computes normal/body-up alignment, ride-offset projection, travel clamp, active contact threshold alignment > .2, maximum penetration correction, and unnormalized slope load projection. |
| Spring, damper and anti-roll | Recovered original kernel | `native_suspension.rs:69–114`; `native_force_path.rs:64–73,115–123`. Previous-compression paired anti-roll, progressive spring, nonlinear asymmetric damping, positive damping discard and nonnegative load are present. Do not replace or retune. |
| Tire force | Recovered original kernel | `native_force_path.rs:124–168` uses wheel point velocity, projected slip, native tire kernel and force/moment accumulation. Geometry/material provenance is the unresolved upstream boundary. |
| Surface friction/grip | Native fallback connected; per-wheel assignment missing | `native_playable.rs:774` supplies the same asset-derived fallback to all four wheels. Lines 484 and 556 also supply its lateral factor to drivetrain/control inputs. No native collision material identity or timed surface transition is connected. |
| Chassis orientation and gravity | Recovered original path | `native_force_path.rs:47–51` integrates prior accumulated forces, clears them, and seeds gravity for the following step. Orientation is torque-driven through `native_rigidbody.rs`. Native mass, collision bounds, inertia and COM are already connected. |
| Contact loss | Implemented kernel, playable restriction | `native_force_path.rs:103–113` calls unloaded-wheel update and clears world wheel force. `native_tire.rs:359–380` clears normal load and tire forces while integrating wheel spin. |
| Airborne motion | Blocked by host support guard in normal play | `native_playable.rs:355–390` calls legacy `world.wheel_ground` at intermediate movement samples. That helper requires all four yaw-only probes to find ground in .7 m up/1.5 m down. Any missing support restores the previous rigid body and zeros linear/angular velocity. Legitimate road edges, partial contact loss and high airborne states can therefore be treated as geography violations. |
| Landing | Partially recovered and connected | `native_force_path.rs:179–194` applies the recovered maximum penetration correction and first-contact angular damping, local Y/Z multiplied by .5 at `006aaeaa..006aaf31`. Full native body collision impulses are absent. |
| Telemetry | Partial | `native_diagnostics.rs:6–35,52–96` exposes wheel state, compression, tire force, plane anchor/normal and grounded state. It does not yet expose material identity, selection provenance, signed distance, point vertical velocity, airborne duration or vertical acceleration. |

The legacy scalar/bicycle vehicle path remains available for callers without a native profile, but the playable original-asset loader enables `native_playable`; audit and integration must target that active path. Legacy ground-height/orientation rules are not evidence that the native force path currently clamps normal driving orientation.

## Contact retention caveat and corrected interpretation

An infinite retained plane can remain supportive after the host query misses. This is an integration ambiguity, **not established evidence that the recovered fallback is wrong**.

`analysis/m5/ghidra-suspension-pow/0x789cc0.txt` explicitly saves old valid bit 0 at `00789ccd`, queries `00779170` or `00786750`, and, on invalid current contact, assigns fallback material at `00789cff..00789d05`. If caller consent and the saved valid bit are both nonzero, `00789d14` restores valid bit 0. This fallback occurs after the selection query, independently of its inside-triangle checks. Signed plane distance is then recomputed at `00789d5f..00789d7e`.

**Completion correction, 2026-10-18:** the previous audit incorrectly identified the compression-dependent argument as retention consent. Stack tracing proves `006716aa..006716c8` computes permission for the cached-triangle fast path; `006716cc` separately pushes literal1 as the fifth argument, retention consent. The pre-completion Rust adapter incorrectly used positive prior compression alone for consent. See the [corrected ABI audit](completion/native/CONTACT-LANDING-AUDIT.md). Do not claim that a `00762d00` containment check reproduces original miss invalidation: containment gates cache reuse, while fallback follows separately. A finite-domain host policy must remain labeled as such; the exact original outer lifetime remains unresolved.

The same native miss branch changes the material collection to fallback while restoring validity. A future material integration must preserve this distinction between retained geometry and surface identity.

## Reusable executable evidence ledger

| Address | Existing evidence | Reuse / unresolved boundary |
|---|---|---|
| `006b1dd0` | `analysis/m5/ghidra-components/0x6b1dd0.txt` | Suspension update caller and ordering. |
| `0069d4d0`, `0068dfe0` | M5 suspension ledger and caller exports | Context construction and force reset. |
| `00671530` | `analysis/m5/ghidra-suspension-deps/0x671530.txt` | Query anchor transform, point velocity, motion/radius extent, compression-dependent cache reuse, literal-true fallback consent and material assignment. |
| `00789cc0` | `analysis/m5/ghidra-suspension-pow/0x789cc0.txt` | Query dispatch, explicit prior-valid fallback and signed plane distance. |
| `00779170`, `00786750` | `analysis/m5/ghidra-contact-radius/` | Targeted native selection dependencies, not yet ported to playable geometry. |
| `00762d00` | Referenced by query exports and `analysis/m5/suspension-kernel.md:124` | Triangle containment dependency; does not alone determine wrapper fallback eligibility. |
| `00402690` | `analysis/m5/ghidra-contact-radius/` | Triangle normal construction, already ported. |
| `0069e290` | `analysis/m5/ghidra-structure/0x69e290.txt` | Physical anchors; vertical anchor comes from body extent, not tire visual center. |
| `006aa020` | `analysis/m5/ghidra-wheel-corrected/0x6aa020.txt` | Authoritative corrected assembly for contact, travel, suspension, forces and landing tail. |
| `0068d800` | M5 COM ledger and native module | Contact-count-sensitive COM; already connected. |
| `0069da90`, `0068e370` | M5 tire evidence and `native_tire.rs` | Loaded and unloaded tire kernels; preserve. |
| `00697620`, `006977f0` | M5 rigid-body evidence | Force/torque accumulation; preserve. |
| `006978f0`, `006a7050`, `0069d120`, `00699fb0` | `analysis/m5/rigidbody-findings.md`, force-path ledger | Integration, orientation/inertia refresh and stop; already connected. |
| `006e9790` | `analysis/m5/ghidra-surface-fallback/`, `tire-inputs.md` | Native fallback class `fb111fef`, collection `90a4d09a`. |
| `006e9660`, `0066a4b0`, `0066a460` | `analysis/m5/ghidra-surface-inputs/`, `tire-inputs.md` | Material wrapper resolution, timed surface selection and hold decrement; per-wheel integration absent. |

Relevant native constants already recovered: inches-to-meters `008a9388=.02539999969303608`, spring/damper conversion `008aae8c=175.12680053710938`, gravity `00891608=9.8100004196167`, normal cap `0089097c=.9998999834060669`, and half factor `008933d4=.5`. Query extent includes horizontal motion times dt, downward motion times dt, and wheel radius, capped by caller extent times .5. `contact_query_extent` exists at `native_suspension.rs:137` but is disconnected from playable world queries.

## Materials and geometry findings available before new analysis

`analysis/m5/tire-inputs.md:9–49` and `surface-attribute-records.json` establish native surface fields: layout `+e4` spin damping, `+ec` longitudinal factor, `+f0` lateral factor, `+f4` hold timer. The native fallback record is file offset `0x7caf0`, layout `0x52f10`, in attributes.bin SHA-256 `3d0362f2c052b2f93576852f504cb7806b14eefbf83b8531d45dc1d430ec6337`. Fallback/asphalt/concrete produce 1/1/1, grass 6/.7/.6. These are recovered values; collision-triangle-to-collection mapping is still missing.

Surface selection uses wheel wrapper `+9c`, layout pointer `+a4`, material collection `+38`, and hold timer `+b0`. `0066a4b0` rebinds when timer <=0 and loads incoming layout `+f4`; while timer is positive it refreshes only for the same collection. `0066a460` decrements this timer. Render texture or mesh names do not establish collision material identity.

Current streamed collision residency follows existing resident sector views. Preserve maximum resident count, load/keep distances, allowed sector set and GPU-ready residency ordering. Separating geography from support must not enlarge Rockport or silently permit traversal into unloaded sectors.

## Evidence-backed integration priorities

1. Recover original collision payload/selection and material keys, retaining existing geography and sector ownership. Do not assume render triangles equal collision triangles.
2. Separate geographic containment from four-wheel support so physical contact loss is representable without resetting the body.
3. Completion correction: fallback consent is now mapped to literal true; recover outer query cache validity/invalidation lifecycle. Preserve the verified wrapper fallback separately from finite-domain host policy.
4. Feed collision-selected plane, material and query validity into the existing suspension/tire/body path. Keep original normal cap and signed distance semantics.
5. Connect per-wheel surface selection and recovered hold behavior, including retained-geometry/fallback-material distinction.
6. Extend diagnostic telemetry without changing physics, then validate contact loss and landing under the playable path.

Preserve the already recovered force law, anti-roll, tire kernels, mass/inertia, drivetrain, integration and landing angular damping. The native maximum penetration correction is a recovered body-response rule; it should not be replaced with a generic road-height clamp. Unresolved body impacts must be documented rather than supplied with guessed restitution/impulse constants.

## Existing validation and limits

M5 includes scalar suspension/contact tests, unloaded-wheel force suppression tests, `crates/nfsmw-vehicle/tests/native_force_path.rs` force tests, and synthetic flat-course handling scenarios. These establish Rust consistency and selected recovered equations. They do not establish original Rockport curb/edge/material/airborne fidelity. Existing scenario traces primarily contain controls, body motion and per-wheel loads, rather than the complete M6.1 contact telemetry requested.

Required new validation includes stationary asphalt, uphill/downhill, flat-to-slope, one/two-wheel curbs, uneven surfaces, material transitions, partial contact loss, jump, landing and road edges. Use original collision geometry when recovered; label synthetic cases explicitly. Matched original gameplay measurements and before/after playable captures remain required for parity claims.

`analysis/m5/force-path-integration.md:55–61` explicitly declares original spatial collision/material/body impacts unresolved and airborne parity unclaimed. Some steering/transmission statements there are historical and superseded by current source. Likewise, the older unresolved body-extent list in `suspension-kernel.md` is superseded by later force-path/body-profile work: BMW body extents [0.938, .621, 2.284] m and native inertia are already resolved. Do not duplicate that work.
