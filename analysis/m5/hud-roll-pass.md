# M5 — original HUD and body-roll investigation

The playable BMW now displays recovered Custom00 tachometer artwork, original
font glyphs, speed, gear and the original English language-table `KM/H` label.
The user's comparison baseline is keyboard, stock tuning, km/h.

## Active HUD integration

`crates/nfsmw-drive/src/hud_assets.rs` reads installed FEng, texture packs,
fonts and language assets. `crates/nfsmw-render/src/hud.rs` renders the overlay
after the world; `Drive::hud_frame` supplies actual simulated speed, RPM and gear.
Nothing in this display path modifies vehicle physics.

Recovered routines include speed conversion/truncation and leading-zero hiding
(`57a540`), RPM rotation (`57a670`: 66 + clamped RPM/range * 228 degrees),
strict dial-range selection (`569730`), gear labels (`5687a0`) and text alignment
(`572300`, `572330`, consumed through `514fd0`). The BMW's 8500 RPM range selects
the original 9000 dial. Numeric labels are right aligned; units are centered.
No unsupported needle smoothing was added.

See [asset recovery](hud-asset-recovery.md), [render evidence](hud-render-evidence.md)
and [source manifest](hud-assets/source-manifest.json) for hashes, offsets,
assembly and bounded Ghidra exports. Original files were not modified.

Custom00 is original artwork, but the original profile's HUDtype/HUDINDEX selection
is not fully resolved. Exact widescreen safe-area behavior, complete font vertex
construction, radial redline/NOS effects, shift effects, pursuit/minimap and the
original upstream speed-cache behavior remain incomplete. NOS is unavailable in
the simulation and is not shown as a fabricated full reservoir. Current scaling
preserves proportions and anchors the overlay to the right.

## Body roll: measured, preserved

Twelve reproducible native-physics cases cover left/right turns starting near
10, 60 and 160 km/h, with coasting and powered keyboard steering pulses followed
by recovery. These are transient tests, not constant-speed circles.

Coasting peak roll magnitudes are approximately 0.149, 0.419 and 1.079 degrees;
powered turn-window peaks are 0.319, 0.718 and 1.029 degrees. High-speed turns lean
outward in both directions. All four wheels retain contact; maximum compression
is 0.077702 m against 0.2032 m travel. No collision or boundary guards fire.
The renderer's orientation agrees with the native quaternion to a maximum
`1 - abs(dot)` error of 1.19e-7. The camera does not mathematically cancel roll.

Recovered suspension, anti-roll, center-of-mass and inertia parameters are active.
No verified physical or renderer loss was found, so suspension, camera and body
dynamics were preserved. Small physical roll alone does not establish equivalence
to the original visual behavior; original pose consumers and matched original-game
measurements remain open. See [investigation](body-roll-investigation.md) and
[scenario summary](body-roll-scenarios/summary.json).

## Validation and reproduction

- Workspace regression tests: 179 passed.
- Installed-asset tests: 10 drive tests plus original FEng/font and English-label
  tests passed, including transmission, idle brake, HUD and 12 roll scenarios.
- Strict workspace/all-target clippy and formatting checks passed.
- Existing bounded Rosewood simulation safety checks passed.
- GPU-rendered captures: 48 flat diagnostic frames and 7 playable Rosewood frames.
  The diagnostic floor is confined to the test harness; playable map boundaries
  and collision guards are unchanged.

Logs are `hud-roll-final-*.log`, `hud-roll-english-label-assets.log` and
`hud-roll-final-format-assets.log`. [Capture state mappings](hud-capture-state-checks.json)
record telemetry-derived expected labels and needle angles, not pixel OCR or
original-game measurements. Camera metadata and vehicle telemetry have separate
sidecars. These are rendered screenshots, not graphics debugger command-stream dumps.

From the repository root in PowerShell:

```powershell
cargo build -p nfsmw-drive
.\target\debug\nfsmw-drive.exe --game-root "D:\NFS MW\Need for Speed Most Wanted 2005" --rosewood
.\target\debug\nfsmw-drive.exe --game-root "D:\NFS MW\Need for Speed Most Wanted 2005" --roll-scenarios analysis/m5/body-roll-scenarios
.\target\debug\nfsmw-drive.exe --game-root "D:\NFS MW\Need for Speed Most Wanted 2005" --roll-gpu-captures analysis/m5/hud-roll-gpu
```

Captures: [playable HUD](hud-roll-world/02-accelerate.png),
[diagnostic captures](hud-roll-gpu). Follow [manual comparison](manual-comparison.md)
with matching stock BMW, input, speed, camera and resolution. M5 remains in progress;
neither full HUD fidelity nor original handling parity is claimed.
