# M12 · Player settings and sound

Open **Settings** from the title screen or **Play** during a pause. Change tabs with Q / E or LB / RB. Use up and down to choose a row, then adjust it with left and right. The mouse can select a tab, highlight a row, and click its arrows. Escape, right click or B returns to the previous screen.

## Storage and changes

[Player settings](../../crates/rockport-game/src/settings.rs) are shared across profiles. Each edit writes a temporary file, syncs it and renames it to `.rockport/settings.json`. With `ROCKPORT_PROFILE_DIR` set, the file lives beside the profile files in that directory. A malformed file leaves the game using defaults and produces a warning. To reset everything, close the game and move just the settings file aside. Editor preferences, the career ledger and the game installation are separate.

| Section | Effect | When it takes effect |
| --- | --- | --- |
| Game | Opponent difficulty, driving HUD, minimap and movie subtitles | Difficulty applies to the next race. HUD and map changes appear when driving resumes. Captions require a timed subtitle track. |
| Driving | Classic or Modern chase, transmission, controller response | Camera and steering apply on resume. Gear selection applies on the next launch of a drive. Drag always uses manual shifting. |
| Controls | Driving key bindings, trigger swap, steering deadzone and gamepad vibration | Applies on resume. Menu bindings stay fixed. |
| Graphics | Borderless or windowed, window size, frame cap, VSync, texture and light quality, shadow and light ranges, reflections, vegetation, scenery distance, particles, bloom, ambient occlusion and exposure | Display options affect the window. Scene settings apply to the driving renderer when the world is ready. The showroom keeps its own light rig. |
| Audio | Master, engine, effects, music, dialogue and scanner levels | Shared gains take effect without rebuilding a stream. |
| EA Trax | Song previews and menu, driving, both or off assignments | The playlist is saved with the other settings. A preview lasts until the next selection, skip or song change. |
| Accessibility | Menu text scale, menu motion, camera shake and motion blur | Text scale affects interface copy. Shake and blur control Modern chase. The stabilization setting reduces corner banking, road bounce and acceleration effects. |
| Language | Menu labels, career text and movie audio | Menu copy and inbox text update on selection. The next movie uses the selected soundtrack and caption table. |

The window starts at 1280 × 720. Borderless uses desktop resolution. Selecting a window size returns to windowed mode. The frame limiter controls presentation independently of the 120 Hz simulation. A driver can fall back to synchronized presentation when it cannot disable VSync.

Texture quality changes the sampled mip level of the base textures. Scenery distance limits submission of streamed meshes while retaining collision, traffic and world residency. **Particles** toggles the environmental effects pass. **Vegetation** controls the density of ground cover. The Low lighting preset omits sun shadows, bloom and ambient occlusion. Their settings are retained for Balanced and High.

Under **Graphics → Color grading**, **Modern** keeps the neutral view and is the default for new and existing profiles. **Classic 2005** adds a stronger golden tone. **Remastered 2005** keeps more natural surface colors. **Grading intensity** adjusts either 2005 preset from 0% to 100% in five-point steps. At 0% both match Modern. Switching presets keeps your last intensity. The HUD, menus and showroom keep their own colors.

**Rain quality**, **Wet reflections** and **Spray quality** persist individually. Disabling **Particles** hides falling rain, impact sprites and spray. Clouds, surface water and sound continue to evolve. The **Effects** audio slider includes rain and rolling water. See the [weather guide](WEATHER.md) for the editor's manual controls.

## Driving controls

| Action | Default keyboard | Windows gamepad |
| --- | --- | --- |
| Accelerate and brake / reverse | W and S, or up and down | RT and LT |
| Steer | A and D, or left and right | Left stick |
| Handbrake | Space | X |
| Nitrous while accelerating | Left Shift | B |
| Shift down and up | Q and E | LB and RB |
| Look left, back and right | J, K and L | Right stick, or Y to look back |
| Pause | Escape | Menu / Start |
| Visit a nearby available location | Enter | A |
| Set a waypoint on the map | M | Menu / Start |
| End a phone call | Backspace | B |
| Next EA Trax song | F8 or media next | — |
| Skip a movie | Escape, Enter or Space | A, B or Menu / Start |

Click **End call** to hang up with the mouse. The first B press during a call hangs up. Release B and press it again to use nitrous. Click anywhere during a movie to skip it. The phone popup consumes pointer input within its bounds so clicking it while driving cannot enter a nearby location. Text entry, key remapping and confirmation dialogs keep their normal controls during calls.

Select a binding and press its new key. Reusing another driving key swaps the assignments. Escape cancels. Arrow keys continue to drive. The Windows host reads the first available controller, applies steering response after the deadzone, and consumes a shift only once. It stops vibrations when focus changes or a menu opens.

## Sound and language coverage

[EA Trax and pursuit music](MUSIC.md) stream from the installed PC music bank through the same output as the four menu cues. **Music** controls the songs and score. **Effects** controls the menu cues. The existing driving mixer separates the engine and transmission from tires, traffic, impacts and police radio. The dialogue slider covers phone calls and the full mixed audio track of a movie, including any music embedded in that track.

English is the default menu language. Spanish covers static labels, settings descriptions and common prompts. Some generated summaries, purchase text, diagnostics and HUD elements remain in English. Rival data and vehicle names retain their installed labels. The career text selector reads compatible installed single-byte tables for inbox messages, subtitles and credits. The movie selector checks for localized story files and falls back to an English clip when a particular translation is absent. A choice appears only when multiple supported languages are available. Phone calls use the single installed speech bank.

## Verification

Run these from the repository root. The last two commands require the supplied installation via `NFS_MW_ROOT`. The full media suite also needs [the local decoders](M11-MEDIA.md).

```powershell
cargo test --offline --locked -p rockport-game -- settings::
cargo test --offline --locked -p rockport-desktop --lib
cargo test --offline --locked -p rockport-runtime --lib installed_game_audio_live_gain_preserves_mix_and_pause -- --ignored
cargo test --offline --locked -p rockport-media --lib -- --include-ignored --test-threads=1
```

The automated checks exercise persisted edits, key swaps, default recovery, menu translation coverage, sound fades, controller input samples and real media decoding. Physical stick calibration, supported motor strength, monitor behavior and long-session audio stability still need hardware testing.
