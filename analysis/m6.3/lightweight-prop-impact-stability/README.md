# Lightweight-prop impact stability

Scope: M6.3B cone/pylon coupling on `feature/rockport-engine`. Original game files
remain read-only. This fix does not expand the catalog or implement destruction.

## Root cause and recovered behavior

The provisional adapter applied generic two-way rigid-body impulses to every
supported prop. The original BMW uses **RBVehicle**, whose derived collision
callback applies an **attribute-gated, vehicle-unaffected response** to movable
smackables. All 284 supported original placements carry that attribute.

The exact branch is `0x69abf0`: for other-body kind 2, unpinned, with attribute
`1f989f01=true`, `0x69ae1f` marks the BMW's temporary collision packet fixed with
zero release threshold. The original solver still uses the BMW's actual contact
velocity, including angular point motion, but omits its responding mass/inertia
and skips its linear/angular impulse writeback. The prop reacts; the BMW's normal
driving continues. This is not a global yaw lock or a mass-based heuristic.

Both supported visual types bind `smackable/cone` (`390ca828`), with materialized
field `1f989f01` at layout `+0x1c` equal to 1. Their contact-release threshold is
zero, and the inherited permanent-pin flag is zero. Sleep is not pinning. BMW
mass remains 1300 and prop mass remains 100; neither driving inertia nor tire
grip is adjusted to obtain stability.

See [native findings](native/FINDINGS.md), [verified source bytes](native/native-coupling-evidence.json)
and [independent base-solver audit](audit.md). The native report closes the BMW's
component inheritance, derived vtable, other-body kind, attribute lookup, pinning
guards, contact velocity calculation and final writeback.

## Implementation

- `rockport-assets/src/props.rs` decodes the original Boolean into immutable
  `vehicle_unaffected` metadata. It rejects invalid Boolean encodings, pinned
  configurations and unsupported contact coefficients instead of inventing a
  response. Original placement, rendering and collision identities stay intact.
- `rockport-runtime/src/props.rs` maps that metadata to session-owned
  `VehicleFeedback::Unaffected`, including authored and streamed originals.
  Inspection exposes the flag read-only; reset/reload rebuild it from the source.
- `nfsmw-vehicle/src/dynamic_props.rs` retains the BMW's swept motion and actual
  contact velocity. For eligible pairs it excludes BMW inverse mass/inertia from
  the impulse denominator and applies the resulting impulse only to the prop.
  There is no arbitrary launch multiplier. Generic bodies default to `TwoWay`;
  policy is never inferred from appearance, category name or mass.
- `native_playable.rs::step_with_props` republishes vehicle motion only when an
  actual vehicle impulse occurred. Unaffected contacts do not introduce even a
  different floating-point speed recomputation. BMW driving, steering, suspension,
  transmission, stored inertia, camera/audio inputs and M6.2 walls remain separate.
- Impact diagnostics record actual impulses for both bodies, relative contact
  velocity, angular increments and solve count. For native unaffected pairs the
  BMW impulse is zero; the prop impulse is not. Pair friction remains the existing
  zero host coefficient, with separate prop/world contacts.

The base hook also has genuine dynamic-contact inertia coefficients `[4,15,3]`
for the BMW and `[1,1,1]` for these smackables. Applicable **two-way** pairs now
use a temporary scaled collision tensor consistently in their impulse denominator
and angular response. Stored driving inertia is unchanged. Heavy synthetic
controls explicitly use TwoWay; no new original heavy archetype is claimed.

## Validation and interpretation

See [validation](VALIDATION.md) and [scenario details/reproduction](SCENARIOS.md)
for the executed matrices, numerical telemetry and regression results. Final
checks passed: 323 workspace tests, 63 installed-data tests, strict Clippy,
workspace build and editor lifecycle smoke. Actual prop impacts matched no-prop
BMW state bit-for-bit over 14,400 paired ticks; launch/tumble was preserved.

The frozen `dynamic_props.before.rs` preserves the pre-fix kernel. An initial
base-vtable-only investigation found the collision inertia distinction and tested
that narrower correction. The subsequent derived RBVehicle audit established the
actual cone-specific rule. Those **tensor-only intermediate** reports and outputs
are retained as investigation history, not the final behavior or accepted result.

Original BMW compound geometry has small real left/right asymmetries. Exact
mirrored mathematical fixtures validate solver symmetry; original geometry is not
modified merely to force numerically identical glancing contacts.

This restores the recovered response classification, not the entire native
32-pass solver. Host normal contact solving, sampled angular CCD, split scheduling,
world contacts, friction and sleep retain documented provisional aspects. No
synchronized original-game trajectory or subjective manual driving acceptance
is claimed. A moving kinematic contact is intentionally not an energy-closed
two-body system; ordinary two-way controls retain their feedback.

## Manual check

In Rockport Editor, strike original cones and pylons at 60, 120, 180, 220 and
250 km/h, centered and with left/right offsets. Use a clear approach and fresh
Play session. The props should still launch and tumble, while their pair contact
must not change BMW motion. Steering, curbs and static walls can still change it.
Inspect `vehicle unaffected true`, repeat through several props, then verify a
static-wall impact separately. Pause, neutral Step, Resume and Stop must retain
their existing behavior; a new Play session restores the original prop state.
