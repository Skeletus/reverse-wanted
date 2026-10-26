# Completion audit: contact lifetime and landing

Evidence type: static assembly re-audit of bounded existing Ghidra exports. No original runtime measurement is implied. All cited exports bind speed.exe SHA256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. Reusing those exports answers the parameter question without broad decompilation or another shared native session. The original installation was not modified.

## Corrected ABI mapping (material finding)

The earlier M6.1 AUDIT/NATIVE claim that positive prior compression controls **retention consent** is incorrect. The untyped decompiler output confused stack parameter roles. Assembly is authoritative:

`analysis/m5/ghidra-suspension-pow/0x789cc0.txt`, entry stack before pushes:

| Initial stack | Role | Evidence |
|---|---|---|
| +04 | wheel anchor pointer | EBP loaded at 789cc6 after two pushes |
| +08 | output normal/signed-distance pointer | EDI loaded at 789d1b after four pushes |
| +0c | permit cached-triangle fast path | passed from +18 after three pushes at 789cd7/789cea |
| +10 | query context pointer | EAX read immediately at 789cc0; nonzero context +5c sent to779170 |
| +14 | permit restoring previous valid plane on query miss | CL read from +20 after three pushes at789d08 |

`analysis/m5/ghidra-suspension-deps/0x671530.txt`: 6716aa..6716c6 builds AL from prior compression at wheel+78 >0 and incoming boolean. 6716cc..6716d7 pushes, in reverse order, literal1, context, EAX, output plane, anchor. Consequently **retention consent is literal true**, while positive compression controls cache reuse. The main caller `analysis/m5/ghidra-wheel-corrected/0x6aa020.txt`, 6aa3b1..6aa3d4, supplies literal1 as that incoming cache-enable boolean too.

`analysis/m5/ghidra-contact-radius/0x779170.txt`, 7791a5..7791cd, and `0x786750.txt`, 78679a..7867b2, prove that the forwarded third argument controls reuse after prior-valid and point-in-triangle762d00 tests. If the cache cannot be reused they search again. It is not the final previous-plane fallback boolean.

789cff..789d14 assigns fallback material on query miss and restores prior valid bit if consent and saved prior valid bit are set. There is **no containment test in this fallback branch**. 789d5f..789d7e recomputes signed distance as dot(old vertex0-current anchor, normal).

### Implementation consequence

At audit time `native_force_path.rs` passed `previous[index] > 0` as `triangle_contact_adapter` retention consent. That is not an exact port of the native caller ABI. Simply replacing it by true permits indefinite support from an old plane beyond a finite mesh edge, unless the surrounding collision/cache lifetime is modeled. Existing behavior can already indefinitely support a level departure because positive compression remains positive.

A bounded adapter may invalidate old geometry when its original finite supporting triangle/domain is no longer available, with native fallback consent represented separately. Such invalidation must be explicitly labeled host adapter policy: it is **not recovered native miss invalidation**. Do not describe762d00 containment as proving native fallback expiry. Tests must include horizontal departure from a level platform with no manual clearing, and reacquisition at a lower platform.

Concrete bounded choice: when the playable finite original-triangle query returns no candidate, clear the adapter's previous contact before the native force pass; pass literal true for the native helper's fallback consent. This avoids inventing a timer or distance threshold and makes gaps remove support. Its limitation is that a numerical seam/query omission loses contact sooner than native cached-plane persistence may do. Original seam continuity and outer lifetime invalidation remain unverified M6.1 fidelity work. Preserve the standalone helper's fallback test to distinguish its recovered algebra from this world-adapter policy.

## Existing recovered behavior to preserve

| Behavior | Original evidence | Port assessment |
|---|---|---|
| Independent wheel queries | 6aa390..6aa3d4 repeats671530 for each wheel | Present |
| Motion-dependent query reach | 671632..6716a7: downward travel + horizontal speed*dt + radius, capped at half caller height | Present; broadphase/precedence remain adapter |
| Compression and travel limits | 6aa3d9..6aa5ef and6aa779..6aa87c | Present in contact_geometry; untyped pseudocode should not override assembly |
| Unloaded wheel | 6aa inactive branch calls68e370; normal load/slip/ground forces clear, wheel torque may still spin wheel | Present; update_unloaded_wheel zeros lateral/longitudinal force and load |
| Extension/contact timer | End of6aa wheel loop writes max(compression,0) to+78; zero compression increments+68 timer, otherwise clears it | Compression extension present; no new arbitrary droop duration justified |
| Gravity/free body | Existing M5 rigid-body6a7050 integration path | Preserve existing mass/inertia/gravity; no generic controller needed |
| Penetration correction | 6aae0d..6aae6f: maximum correction adds to wheel anchor Y and body via virtual+7c | Present body-Y correction; this is recovered depenetration, not a new road-height clamp |
| First regained contact | 6aae72..6aaf2f: current count nonzero and previous count zero; local angular+94/+98 multiplied by8933d4=.5 then transformed to world | Present in native_force_path; do not replace with invented landing impulse |

The recovered landing tail does not establish complete body-impact impulses, restitution, or native convex impact response. A finite stable synthetic drop establishes the Rust force contract only.

## Acceptance boundary

M6.1 requirements: finite support/contact loss, per-wheel extension and tire-force suppression, gravity/free orientation, suspension recovery on lower or raised support, repeated loss/reacquisition, material preservation, deterministic telemetry, flat baseline regression, and visual validation. Controlled top-surface curb fixtures can exercise these without a convex solver; label them synthetic and do not claim vertical curb-face collision parity.

M6.1 unresolved original fidelity: exact native cache/invalidation lifecycle, query overlap precedence, matched original jump/landing measurements. Any adapter policy must remain in this category even if all contract tests pass.

M6.2: general convex chassis/obstacle and vertical curb-face impacts, side-wall collision, dynamic props and their relative velocity/impulses. These do not excuse missing M6.1 top-support/contact-loss/landing contract tests, but their absence must qualify real curb traversal claims.
