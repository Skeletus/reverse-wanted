# Lightweight-prop impact stability

**Superseded intermediate investigation.** The later derived RBVehicle callback
proves an attribute-gated vehicle-unaffected rule for the supported cone/pylon
set. Assertions below denying one-way evidence are historical and no longer
the conclusion. Read [the final report](README.md) and native/FINDINGS.md.

Scope: M6.3B cone/pylon coupling on `feature/rockport-engine`. Original game files
remain read-only. This change does not expand the catalog or implement destruction.

## Root cause

The provisional adapter treated the BMW's **driving inertia** as its dynamic-contact
response inertia. The original game has separate contact-specific coefficients.
The supported BMW inherits `rigidbodyspecs/racers`, whose dynamic-pair angular
inertia multipliers are `[4, 15, 3]`. Cones and pylons inherit smackable coefficients
`[1, 1, 1]`. Omitting the racer factors makes the same upright local-Y contact
torque produce fifteen times the intended angular increment. The exact impulse
also changes because this tensor participates in the contact denominator.

This is not a cone mass correction. Original BMW mass remains 1300, and the
recovered cone/pylon mass remains 100. The original optional collision-mass factor
is zero for both configurations. There is no evidence for one-way coupling or
zeroing all feedback to the BMW.

The old adapter already admitted at most one child-primitive contact per stable
prop identity per tick and rejected duplicate identities. It applies no pair
friction. Neither duplicate same-ID contacts nor pair friction explains the
single-impact angular excess. Off-center lever arms produce real torque, but the
wrong response tensor amplified the BMW's response. Additional timing/contact
approximations remain documented below.

## Native evidence

See [native findings](native/FINDINGS.md), [machine-readable original bytes](native/native-coupling-evidence.json)
and the [independent audit](audit.md). Both bodies' dynamic-pair callbacks lead
through `0x698650 -> virtual +0x38 -> 0x6982a0 -> 0x488f70 -> 0x486bd0`.
The native contact solver scales the local inertia before computing its world
inverse. Its impulse helper and final writeback retain the resulting angular
response; there is no compensating unscale.

The static-wall callback uses a different slot and different coefficients. This
fix intentionally does not change the existing M6.2 static-wall path.

## Implementation

- `rockport-runtime/src/native_body_profile.rs` reads the actual inherited
  dynamic-pair coefficients at rigidbodyspecs layout `+0x30/+0x34/+0x38` and
  rejects unsupported optional mass adjustment. Existing driving inertia stays
  unchanged. `native_handling.rs` carries this separate response configuration.
- `nfsmw-vehicle/src/dynamic_props.rs` adds explicit `CollisionResponse` and
  `step_with_vehicle_response`. It derives a temporary contact inverse tensor,
  using it consistently in the angular effective-mass term and applied angular
  impulse. Linear impulses remain equal and opposite. No yaw lock, speed clamp,
  guessed attenuation constant, or launch boost is introduced.
- `native_playable.rs::step_with_props` passes the recovered response. Ordinary
  vehicle stepping, steering, tire forces, transmission, mass, and stored local
  and world inverse inertia are unchanged.
- `rockport-assets/src/props.rs` verifies the supported smackable contact factors
  are unit scale with no mass override. Unsupported configurations fail closed.
- `native_diagnostics.rs` exposes read-only body/response snapshots. Impact
  diagnostics include relative contact velocity, actual angular increments and
  the host's one analytic solve per pair. Pair friction remains zero; world-contact
  friction is the separate existing provisional M6.2 adapter.

The generic `step` entry point retains unit coefficients for synthetic bodies;
the actual original BMW path supplies its asset-derived coefficients explicitly.

## Validation and remaining limits

See [validation](VALIDATION.md) for executed commands, before/after numerical
results and the distinction between controlled replay and original-world cases.
The frozen `dynamic_props.before.rs` preserves the exact pre-fix kernel for
counterfactual replay; it is evidence, not an alternate live physics path.

This is recovery of one native response distinction, not a port of the complete
original 32-pass pair solver. The host remains a one-pass analytic normal solver,
with sampled angular CCD, precomputed impact ordering and split vehicle/prop
integration. Contact lever arms use interpolated poses while velocities/inertia
come from the current split-step state. These approximations were audited but
are not established as the primary reported instability. Original friction,
activation, sleep and world-contact fidelity gaps remain open. No synchronized
original-game impact trajectory or subjective manual driving acceptance is
claimed by numerical tests.

## Manual check

In Rockport Editor, drive through the existing original cone/pylon placements
at 60, 120, 180, 220 and 250 km/h, with centered and left/right offset approaches.
Use a saved approach and a fresh Play session for each comparison. Cones should
still translate, rotate and tumble; the BMW should receive modest contact feedback
without the prior large heading kick. Repeat through a row, then test an ordinary
static wall separately. Pause, neutral Step, Resume and Stop should preserve the
existing lifecycle, and a new Play session must restore the original poses.
Do not use the heavy synthetic control as a claim of newly supported heavy props.
