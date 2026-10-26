# M2 comparison evidence and acceptance plan

Investigation date: 2026-10-13. This document records read-only local inspection.
The original executable was not launched, and the installation was not modified
by this investigation. No original-game comparison has been completed here.

## Candidate scene

The sector investigation selected sector 141 as a small initial scene. Its source
range in `TRACKS/STREAML2RA.BUN` is `0x095d0800`, length 207,200 bytes. Names include
`TRN_CT_Terrain_Colonial` and `TRN_CT_Props_Colonial`. Reported approximate original
Z-up scenery bounds are X 262–410, Y 2370–2562, Z 164–175. These are observations
from the sector investigation, not an identification of a named game district.
In particular, “Rosewood” is not yet established by this evidence.

Use the final sector parser/manifest as the authority for exact instance IDs,
bounds, geometry keys and transforms; the approximate values above are a lead
for selecting a comparison viewpoint.

## Existing local evidence

The repository's existing PNGs are extracted textures or captures from the
independent M1 renderer. They are not images produced by the original game.
No original-game screenshot or gameplay recording was found in that inventory.

The installed `Support/European Help Files/en-uk/gameplay.jpg` was visually
inspected: it is a tiny controller icon, not useful scene evidence.

Potential original data sources, under the supplied game root:

| File | Observed structure | What it can establish |
| --- | --- | --- |
| `TRACKS/L2RA/TrackMaps.bin` | 63,560,768 bytes; one top-level `0xB3300000` texture-pack chunk; embedded `Location2\\RegionA\\Pipeline\\TrackMaps.tpk` and `TRACK_MAP` names | A decoded map image may corroborate road shape or route identity. It does not establish perspective rendering or building placement. |
| `TRACKS/L2RA/MINI_MAP_1_1_1.BIN` | 118,396 bytes; top-level `0x0003A100` chunks containing JDLZ blocks | Potential route/map comparison after decoding and identifying coordinates. No coordinate mapping is claimed here. |
| `TRACKS/L2RA/TroughBoundary.bin` | 452,068 bytes; exact top-level traversal of `0x00034190` chunks; names such as `TRN_CP_IL_Road_A_01` | Potential independent boundary-to-mesh consistency check after native format evidence. It is not an original framebuffer. |
| `MOVIES/attract_movie_english_pal.vp6` | 40,132,924 bytes; starts `MVhd`, contains `06PV`, `SCHl`, `MV0K` tags | Shipped video could supply a landmark comparison if a relevant frame is found. No matching scene/frame has yet been identified. |
| `MOVIES/*tutorial_english_pal.vp6` | Installed pursuit, drag, speedtrap, tollbooth and bounty tutorial video files | Further candidates for actual depicted roads; filename alone does not prove sector 141 is shown. |
| `GLOBAL/DEMO_GLOBAL.BUN` | 57,220 bytes; `0x00030210` frontend chunks, embedded JDLZ | Not evidenced as a replay. |
| `GLOBAL/DEMO_MARKETING.BUN` | 149,120 bytes; frontend chunks and texture pack, `OPM_MARKETING` and milestone-image names | Not evidenced as a replay. |

SHA-256 values for reproducibility:

* TrackMaps: `50102cb41245b41d48b0ca3d7c62286afbffa1482579166466f7f05002b7d4a9`.
* TroughBoundary: `682e73bd7e49a88e01a79ed9eae449f31ea8bc17c98eb096bddffd1320932677`.
* Attract video: `6d1bb0897f579b0bdc5f6931c65e52c2b459979ef37ec3d62fd6eb98a55a464e`.

`ffmpeg` and `ffprobe` were not found on PATH; the default Python environment
has no PyAV, imageio-ffmpeg, OpenCV or imageio. No decoder was installed and no
video was executed or decoded in this investigation.

## Required original-game comparison

1. Render the selected sector in Rust and preserve an overview plus at least two
   road-level viewpoints. Store camera position, orientation, projection/FOV,
   source-to-viewer axis convention, mesh IDs and source-file hashes alongside
   each image. Preserve the manifest of unresolved texture/material bindings.
2. Identify the location in the original game by a distinctive combination of
   road curvature/intersection, retaining wall, building silhouette and texture
   signage. Prefer direct original-game captures at that location. Parent task
   controls whether/how to obtain these captures without modifying installation.
   A shipped-video frame is a fallback only if the landmark is unambiguous;
   preserve video hash and timestamp/frame index.
3. Match viewpoint as closely as practical. Without a measured original camera,
   state that the alignment is approximate. Do not claim pixel equivalence from
   approximate camera alignment.
4. Compare road topology, terrain elevation, relative building placement,
   object orientation/scale, landmark silhouettes and texture identity/UV
   orientation. Explicitly report missing objects, missing neighboring sectors,
   incorrect LOD selection, material fallbacks and transparency discrepancies.
5. Record original-game settings that affect appearance when available, and
   distinguish geometry/material errors from intentionally simpler renderer
   lighting, shadows, fog, sky or post-processing.

A consistency test using two data chunks in the same installation is valuable,
but it does not satisfy “validate the scene against the original game” on its
own. A successful GPU render also does not close that criterion. Keep this
acceptance item pending until the reference and comparison results exist, or
until the user explicitly verifies the reconstructed location against gameplay.

## Existing renderer and smallest camera changes

The current `nfsmw-render` public API accepts world-space triangle meshes in
right-handed Y-up coordinates; instance transforms must be applied by the
scene importer. It already supports arbitrary scene bounds, orbit, pan, zoom,
reset and PNG captures with a camera matrix. These are adequate for a sector
overview without replacing the renderer or using a game engine.

Initial limitations found in `crates/nfsmw-render/src/lib.rs`:

* `Camera::new` targets the bounds center, starts at 2.75 times the radius, and
  uses fixed yaw 0.85, pitch 0.27 radians. It cannot accept a known viewpoint.
* Zoom distance is clamped to 0.15–25 times the radius; the near plane is 0.005
  times the radius. These can obstruct close road-level inspection of a large
  scene even though overview rendering succeeds.
* W/A/S/D currently pan in the camera's image plane. They are not fly controls.
  Input is handled on pressed key events with `ControlFlow::Wait`, so existing
  movement relies on keyboard event repetition rather than elapsed time.

Recommended optional additions while preserving M1 defaults: an explicit
camera-pose option, configurable near/far planes, and fly mode with yaw/pitch
look, local horizontal forward/right and world-up movement. Fly mode should
track held keys and use elapsed time per frame, clear held state on focus loss,
and preserve reset/capture controls. A camera preset alone is the smallest
change needed for reproducible road-level captures; fly mode is useful but is
not independently required by M2's acceptance criteria.

Renderer lighting is already documented as ambient/directional, with one mip
level, repeat/bilinear sampling, alpha cutout and mesh-sorted transparency.
Those limitations must remain explicit in comparison claims.

### Implemented camera support

The parent requested the smallest camera extension, now implemented in
`crates/nfsmw-render/src/lib.rs`. `Options.initial_camera: Option<CameraPose>`
accepts target, yaw/pitch in radians and distance. `Options.camera_limits:
Option<CameraLimits>` accepts absolute near/far planes and minimum/maximum zoom
distance. Omitted settings preserve the M1 defaults exactly. All supplied
numbers must be finite, planes/distances positive and ordered, pitch within
±1.48 radians and initial distance within zoom limits. Validation occurs before
window/GPU creation. Captures retain the camera settings through the existing
debug metadata. Fly mode was not added; explicit camera poses support
reproducible close-up comparisons without guessing road positions.

### Vertex color support and alpha observation

The renderer now accepts per-vertex `color: [f32; 4]` through Float32x4 vertex
attribute 3 and interpolates it into the fragment shader as a diffuse RGBA
multiplier. M1 passes white and preserves its appearance. The renderer rejects
nonfinite color components. This is a viewer shading policy, not native shader
equivalence.

A read-only inventory used the vertex offsets in `mesh-sector141.json` and
`mesh-referenced-global.json`, reading byte 27 of each vertex (the high byte of
the packed ARGB word at +24), stride 60 for formats 1/3 and 36 otherwise:

* All referenced global model vertices have alpha 255.
* The terrain and two road solids in sector 141 have alpha 127 in all 826
  format-1 vertices: `6650c4a8`, `d61668f9`, `d61668fa`.
* Three Colonial props format-0 streams have varying alpha, including 0, 5 and
  6: `0e7d1c87`, `0e7d1c88`, `3abc0051`.
* Other inspected sector streams have alpha 255.

The inventory includes all local solids, even if the scene selects fewer LODs.
It does not establish the original alpha semantics. Uniform road alpha 127 is
consistent with a blend-weight role, but that is a hypothesis. For opaque world
surfaces, treating it as literal opacity would require additional native shader
evidence. A documented M2 policy that preserves RGB but uses vertex opacity 1
avoids interpreting these values as holes/fading while retaining raw ARGB in
the asset decoder. Parent scene importer owns that policy decision.
