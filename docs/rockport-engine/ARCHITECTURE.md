# Rockport Engine

Architecture approved in the implementation request. The implementation status and
acceptance evidence are tracked separately in `STATUS.md`; approval of the design
does not mean all migration gates have passed.

## Boundaries

The engine is specialized for Most Wanted. Original installation files are read-only.
`nfsmw-vehicle` retains the existing equations and configuration path. `nfsmw-formats`
retains the original decoders. Original evidence under `analysis/` remains authoritative
for recovered behavior and its limitations.

* `rockport-assets`: BMW and sector assembly, bounded attribute lookup, small original catalog.
* `rockport-world`: residency/visibility, ground-world assembly, optional editor picking.
* `rockport-document`: versioned authoring documents, opaque components, commands,
  per-file atomic writes, external conflicts, writer locks and recovery snapshots.
* `rockport-runtime`: shared integration, retained diagnostic scenarios, Bevy ECS
  sessions, audio/camera/HUD, project validation and standalone project adapter.
* `rockport-desktop`: native window/event/input services and standalone driving loop.
* `nfsmw-render`: existing world/HUD passes, resource upload, viewport texture target.
* `rockport-editor`: Windows UI, authoring, project handling and temporary Play session.
* `nfsmw-drive`: compatibility executable. No project means the original CLI behavior.

Viewer crates re-export the extracted asset modules. The renderer's old driving entry
point remains a compatibility bridge for external examples; actual runtime entrypoints
use the desktop application loop. Do not delete bridges before regression acceptance.

```mermaid
flowchart TD
  Editor[Editor] --> Documents[Documents and commands]
  Editor --> Session[Runtime session / isolated ECS]
  Game[Standalone] --> Session
  Editor --> Desktop[Desktop / input]
  Game --> Desktop
  Desktop --> Renderer[Existing renderer]
  Session --> Vehicle[Unchanged BMW simulation]
  Session --> World[Streaming and collision world]
  World --> Assets[Original asset services]
  Assets --> Formats[Original decoders]
```

## Persistence contract

`project.rockport.json` contains version, UUID, world profile and ordered layer
references. `layers/<uuid>.layer.json` contains version, name, visibility, lock,
Play inclusion and entities. The three layer properties are independent.

Entities and route points use UUIDs. ECS entity IDs and GPU handles never appear
in saved documents. Known components have named/versioned envelopes; unknown
component payloads are retained as raw JSON. Known-field edits preserve unknown
fields semantically, including arbitrary-precision JSON numbers.

Version 1 components: transform (position/quaternion), static visual (asset reference),
marker, polyline (ordered identified points), player spawn (position/yaw), and
static collider (intention/reference only). A collider is not a working obstacle.
No traffic, police, racing, navigation or scripting semantics are inferred.

The document is the save authority, never the ECS. Play copies the document and
freezes authoring/history; Stop discards the session. Commands preserve identities
on undo/redo; duplication allocates new entity and route-point IDs.

Writes use a same-directory temporary, sync and replacement. New layer files are
published before their manifest reference. Removal changes the manifest but retains
the old layer file. Rename changes metadata, not the UUID filename. Failed files
stay dirty; successful files stay saved. No cross-file atomic transaction is claimed.

External hashes are checked before replacement; explicit overwrite acceptance binds
to the observed revision. The cooperative project lock does not protect against
arbitrary programs that ignore it. Windows replacement/crash behavior must be tested;
there is no claim of guaranteed durability against every hardware/power failure.

Recovery snapshots are separate complete sets, every 60 seconds while dirty, retaining
10 complete sets. Publication follows completion/hash validation. Recovery never
overwrites official files and must remain dirty until explicit save. Untitled
documents use `.rockport/unsaved/` under the working directory. Original assets and
Undo/Redo history are excluded. Schema migrations operate on new copies; unsupported
versions are never guessed or rewritten.

## Runtime lifecycle

Bevy ECS 0.18.1 is isolated, with explicit single-threaded scheduling. The BMW remains
one simulation unit. A session owns its mapping of persistent IDs to ECS entities.
Asset workers communicate through session-scoped channels, which are discarded on
Stop; they never publish directly into another session.

Physics is 120 Hz. Pause clears debt and input actions. Step is one neutral tick.
Presentation consumes the admitted simulated duration, preserving the existing
camera's approximately 60 Hz accumulation. No extra physics tick is used to update
a camera. Resume discards wall-clock pause duration. Audio controls pause while the
device may continue callbacks and its short transport fade. Step stays silent.

Editor preparation runs on a worker and transfers CPU state without an audio device.
The main thread activates the accepted result and creates audio. Cancel drops its
result channel: late results release their own world resources and cannot start Play.
Saved projects are read by standalone without claiming the editor writer lock.

Spawn preparation uses the existing constructor: ground lookup, four-wheel support
and obstacle rejection. Requested and admitted height are compared. Adjustment
requires explicit acceptance. Zero enabled spawns uses the existing default;
multiple enabled spawns are an error. No arbitrary pitch/roll initialization.

Unknown executable components block Play. Missing visuals and unimplemented
colliders require explicit acknowledgement to omit. Noninteractive standalone
launch refuses any required acceptance. Excluded layers remain intact but do not run.

## Editor scope

One viewport alternates between free-camera authoring and gameplay. Original
placements are inspectable only. Picking retains package/scene/placement identity
before GPU batching and is geometric, not alpha-perfect. Route placement is not
proof of driveability. Own visuals are separate from original visibility and
never implicitly generate collision geometry.

Scale, multiselection, parent-child transforms, external imports, live editing,
scripts, dynamic plugins and gameplay systems are outside the MVP.

## Rollback

Baseline commit: `5d3f005` (full SHA recorded under `analysis/rockport-engine/h0`).
Baseline executable, source hashes, test logs, simulation trace and sector-141
captures are preserved there. Do not overwrite those artifacts. Revert an entire
accepted milestone rather than mixing old runtime libraries with new documents.
Schema-v1 authoring data is separate from original assets. No migration should
require changing the original installation.
