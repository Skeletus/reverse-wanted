# Independent reference-camera evidence review — 2026-10-18

Reviewed the existing recording analysis, measurement CSV, evidence manifest,
diagnostic protocol, reconstruction report and recording-projection comparison
metrics. Visually inspected the original measurement contact sheet, alternating
side-view and crest contact sheets, original/Rust stationary and high-speed pairs,
and launch before/after pair. This review does not rerun gameplay or independently
recover executable algorithms.

## Available evidence

The source video remains present at `video-gameplay/gameplay-video.mp4` (586,468,631
bytes). Its existing manifest identifies SHA256
`04cf05f9a613f525165af122560e360d3b3e593bef2c7421bc1b68b05b4c8a8a`,
1280×720, 30 fps and 8,710 frames. This review checked file size and artifact counts,
not a fresh source hash. There are 91 extracted frames, 12 manual measurements,
and 182 existing recording-compatible Rust GPU PNGs.

| Requested case | Existing original timestamps | Evidence boundary |
|---|---|---|
| Stationary | 27; 277–278 s | Rounded HUD zero; startup/recovery state, not settled idle |
| Launch / low speed | 27–35 s; 280 s | Grade, steering and initial settling are mixed |
| High-speed acceleration | 123–136 s | 315, 338 and 345 km/h annotated; blur and road vary |
| Constant speed | None isolated | Similar HUD values do not establish cruise equilibrium |
| Gentle steering | 150–154; 161–165 s | Road bends, not timed symmetric steering pulses |
| Sharp turns / lateral view | 37–43; 54–60 s | Both relative side orientations visible; input and slip unknown |
| Drift | No verified sustained drift | Side visibility alone cannot prove tire slip |
| Braking | 37–43; 275–280 s | Lamps/speed changes mixed with turning and transients |
| Gear changes | 31.9–34.1 s | Gear display transitions localized; no isolated camera kick |
| Terrain | 68–71 s | Visible grade changes; brake lamps and speed changes also occur |
| Recovery | 39–43; 275–280 s | Qualitative framing restoration; no fitted time constant |
| Reset | No isolated event | Requires a controlled original-game sequence |

## Concise observable specification

Rear-facing moving samples generally retain the BMW in the lower middle of the
screen: rectangle center x approximately 0.494–0.518, y approximately 0.700–0.733.
Their widths are approximately 0.197–0.237 of the screen. These ranges describe
selected images, not an invariant or replacement camera tuning rule.

The launch changes from large, bottom-clipped framing to smaller fully visible
framing. High-speed samples do not establish continued monotonic zoom-out: width
at 31 s / 64 km/h is 0.2313, and at 130 s / 338 km/h is 0.2359. Large side-view
extents during the corner cannot be compared directly with rear-facing widths.
Framing changes between 277 and 278 s despite both HUD readings showing zero.
Camera state therefore cannot be represented by displayed speed alone.

No exact eye distance, height, pitch, FOV, yaw-lag constant, velocity blend or
terrain correction is identifiable from these uncalibrated images. Original
function/data evidence must establish those independently. Existing reports record
prior user confirmation of CLOSE mode and WidescreenFix Scaling1; retain that
provenance instead of attributing the patched projection to unmodified speed.exe.

## Measurement and comparison limitations

Manual original boxes include visible body/wheels/wing and exclude shadows and
blur where practical. Reported edge uncertainty is ±5–12 pixels per edge, so
width uncertainty may be ±10–24 pixels. Bottom-clipped height is a lower bound.
Centers are visible rectangle centers, not chassis centers. Rust bounds project
all mesh vertices, including off-screen extents; they are not the same estimator.
The existing 1.08 BMW width modification is another declared comparison variable.

The original130/Rust350 pair visibly has similar apparent width but different
vertical position, road, blur and body appearance. The original stationary image
clips the bumper while Rust leaves space below it. Similar width is insufficient
for camera parity or a calibrated FOV claim. Existing pairs are appropriately
labeled illustrative and unsynchronized.

The controlled comparison separates distance and projection: imposed 350 km/h
uses active boom 5.496 m versus previous-host 6.245 m, yet active width is 300.21 px
versus previous-host 327.85 px. A shorter boom can produce a smaller on-screen car
when projection changes. The launch-0720 pair likewise visibly shows a smaller
active image. Do not describe this pass as uniformly enlarging the car or infer
the reported excessive-distance root cause from silhouette size alone.

Whole-scenario endpoint summaries need care: the existing braking fixture ends at
−86.47 km/h, so it includes reverse travel; launch ends near 119.31 km/h with
638.32-pixel active width, and turn/recovery endpoints near 108.4 km/h with
approximately 654-pixel width. These are declared fixture results, not verified
original behavior. Inspect event windows and complete trajectories before making
claims about braking-only response, steady speed or recovery settling.

## Outstanding deliverables

Existing artifacts supply representative timestamps, normalized measurements,
annotated images, original-versus-Rust pairs and reproducible diagnostic scenarios.
They do not supply a synchronized original/Rust replay or measured original
heading/pitch/temporal response curves. No controlled original cruise, long idle,
sustained drift, reset, symmetric turn inputs or isolated obstacle sequence is
established. The original terrain/collision/procedural-motion and render-pose
dependencies remain explicit limitations in the reconstruction ledger.

A defensible next validation step records identical close-camera/projection
settings, road start, timed inputs and camera settling, then aligns by observable
events rather than speed alone. Measure the same visible silhouette definition
in both streams, retain uncertainty and clipping flags, and compare response over
time with Rust eye/target/FOV/body/guard telemetry. Until then, these assets verify
integration and expose differences; they do not establish original-game parity.
