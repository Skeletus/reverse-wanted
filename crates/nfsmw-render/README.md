# Standalone GPU viewer

`nfsmw-render` accepts decoded, assembled triangle meshes from the caller. It has no
dependency on the original executable, plugins, or a game engine. The API is
`run(Scene { meshes }, Options { ..Default::default() })`. Positions and normals
are in right-handed, Y-up viewer coordinates; texture pixels are top-to-bottom RGBA8.
The caller supplies material tints and transparency classification.

Controls: left drag or arrow keys orbit, right/middle drag pans, mouse wheel or
`+`/`-` zoom, `R` resets, `Esc` closes. `P` or `F12` captures PNG and camera metadata
when `capture_dir` is set. Real camera input events are recorded in
`input-events.log` in that directory.

With `self_test: true`, a real window and GPU render five states (initial, orbit,
zoom, pan, reset), capture them, then exit. This exercises the shared camera math,
render pipeline, GPU readback, and PNG output; it does **not** substitute for a test
of OS mouse/keyboard event delivery. The parent application must supply original
asset data for an asset validation run.

The `nfsmw-drive` game uses the Rockport desktop host. In gameplay, **Esc**
opens the [pause and loading studio](../../docs/rockport-engine/M12.1-STUDIO.md).

The legacy viewer's `run_driving` adapter uses WASD/arrows, Space handbrake, Q downshift,
E upshift, R reset, F12/P capture, and Esc quit. Each Q/E physical press queues one
`DrivingInput.shift_delta` action (+1/-1), consumed in order once per fixed tick.
Holding a shift key or OS key repeat does not generate repeated shifts. A render
frame without a simulation step retains pending actions; focus changes and reset
clear them. This is a host keyboard adapter using the supplied recording's keys;
the original game's keyboard repeat/debounce policy remains unverified. The
caller owns transmission acceptance and transitions; scripted smoke-test controls
do not emit manual shifts.

The viewer uses depth testing, sRGB textures/output, bilinear repeat sampling,
ambient and directional lighting, alpha cutout, and distance-sorted transparent
meshes. Transparent sorting is per mesh rather than per triangle. It intentionally
does not claim to reproduce the game's proprietary shaders, paint reflections,
or chase-camera behavior. Textures have one mip level. There is no culling because
the caller may supply parts with differing source winding conventions.

Dependencies use the published wgpu 0.19.4 and winit 0.29.15 APIs; the checked-in
workspace lockfile supplies the actual resolved versions. API references:
<https://docs.rs/wgpu/0.19.4/wgpu/> and <https://docs.rs/winit/0.29.15/winit/>.
