# M6.3C pre-change audit

Branch: `feature/rockport-engine`. The accepted lightweight response is retained.
The initial dirty checkout is recorded in `baseline-git-status.txt`; existing
M6.2/M6.3 and Master Volume edits are not discarded. Original installed files
are input only. This investigation does not include Pursuit Breakers.

## Existing integration points

| System | Current contract | Destruction dependency |
| --- | --- | --- |
| Original props | `rockport-assets::props`: exact registration/handle/scenery join, 284 admitted cone/pylon placements | Verified per-archetype transition and resource references before admission |
| Physics | `nfsmw_vehicle::dynamic_props`: deterministic pair reports, world contacts, explicit VehicleFeedback policy | Recovered trigger evaluated once; no changes to BMW integration |
| Runtime | `PropRuntime` owns bodies, immutable originals, impacted/hidden sets and unload metadata | Separate destruction/effect state from authored documents |
| Renderer | Scene load/unload and instance transform/visibility updates | Original replacement/fragment ownership; no generic particle engine exists |
| Streaming | GPU-ready admission and stable registration offsets | Admit resources before effects; release owned temporary resources on departure |
| Audio | Original BMW engine/skid/transmission bank controllers, CPAL final MasterGain | Resolve Effects registry through actual bank/sample/controller before environmental playback |
| Editor | Read-only prop text inspection; isolated Bevy session, neutral Step, Stop drops runtime | Expose verified destruction state and unsupported dependencies without authored runtime mutation |
| Authored props | Persistent UUID, shared catalog, original visual/collider ownership; custom physics rejected | Admit only verified original archetypes; reject undocumented settings |

## Implementation order

1. Recover the native eligibility/transition and exact original placement join.
2. Decode required original resources with range/mutation validation.
3. Implement the smallest verified runtime transition, original rendering and collision changes.
4. Connect original sound and particle mappings, transport and lifetimes.
5. Validate real placements, repeated events, unload/reload and editor/standalone lifecycle.

Release from a fixed contact is not automatically mesh destruction. An Effects
reference is not automatically an audio sample. Unsupported dependencies cannot
be replaced with generic content to satisfy acceptance.
