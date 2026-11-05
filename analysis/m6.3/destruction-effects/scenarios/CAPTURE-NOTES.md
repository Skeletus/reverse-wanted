# Capture validity

The initial `757-60-particles-capture` run recorded correct simulation telemetry
but rejected singular zero-scale visibility transforms before writing images.
The capture adapter now uses explicit hidden-mesh indices, preserving invertible
original pose matrices.

The next `757-60-capture-final` and `771-60-streamed-capture-final` image sets are
**superseded visual artifacts**. Their default renderer clipping distances were
scaled to the flattened world bounds. The recorded 757 near plane was 9.925682 m,
which cut away the nearby BMW rear in before/tick000 frames; the larger streamed
771 scene clipped the entire nearby doorway and car. This was not missing BMW
geometry, runtime destruction of the car, or a physics response.

The diagnostic capture now supplies explicit 0.05 m near/10000 m far planes. This
changes only the offline inspection camera; the live chase camera, BMW assets,
vehicle model and world geometry remain unchanged. Reviewed captures use a new
output directory so failed attempts and numerical evidence remain auditable.
The subsequent `*-capture-reviewed` sets revealed that the fixed inspection eye
was itself inside a legitimate nearby building wall. Those views are also not
accepted visual evidence. The final adapter retains `Drive.frame()`'s existing
runtime chase camera and obstacle response; it does not move or suppress the
occluding world geometry.

Each captured particle frame is submitted through the live unlit alpha/additive
pipeline using its original InGameB textures and recovered sprite fields.
Particle counts are recorded in `summary.json`; before-spawn fragments are hidden
explicitly rather than moved to invented coordinates. These are reconstructed
runtime captures, not original Most Wanted footage or matched parity measures.


## Final native-camera captures (2026-11-04)

Both `757-native-camera-final` and `771-native-camera-final` completed using the existing Drive chase camera, with offline near plane 0.05m. Each contains before, tick-000, tick-001, tick-012, tick-060 and tick-180 PNGs and telemetry. Before/tick-012 images at both placements were visually reviewed: source removal, original fragments and mapped particle batches are visible, without the earlier BMW near-plane clipping. Sector757 uses a single-sector scene with missing distant background; sector771 includes streamed neighboring geometry. These supersede the earlier fixed-camera attempts for visual evidence. They do not establish native-game parity or live editor/standalone equivalence.
