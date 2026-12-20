# PC weather evidence

**Keep the existing handling.** The installed `asphalt` and `wetpaved` layouts agree byte for byte. The weather code changes the view, audio and effect state. The wheel functions inspected here provide no basis for changing grip during rain.

## Scope and repeatability

I inspected the local 32-bit PC build at image base `0x400000`. Addresses below are virtual addresses for this build. Asset offsets are file offsets. The evidence is static. No original game binary, shader, texture or tuning data was modified.

| File | SHA-256 |
| --- | --- |
| `speed.exe` | `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c` |
| `TRACKS/L2RA.BUN` | `7973374e53aa079cd4a8ec4011dd9aa11c680ca1868311ca4f4216fbd97b008f` |
| `GLOBAL/attributes.bin` | `3d0362f2c052b2f93576852f504cb7806b14eefbf83b8531d45dc1d430ec6337` |

REA `inspect_pe_resources` returned `ev_383b429e1b4d5973a6b2d4dfc03b8bb514f249444de525e04856a37f94edb92c`. I checked the resource payloads against its SHA-256 values. REA's full Ghidra import exceeded 330 seconds. For code, I used Ghidra 12.2 headless with [M5Focused.java](../../tools/M5Focused.java) and the matching read-only project. I checked the x87 comparisons and clock arithmetic against disassembly. Local results are under `target/weather-analysis` in `rea-resources.json` and `seeds/0x<address>.txt`. Those generated files are excluded from Git.

## Regional weather and transitions

The [track reader](../../crates/nfsmw-formats/src/weather.rs) decodes the fields that `0x75e910` and `0x74b420` load from `0x8003b600 → 0x8003b601`. The game hashes case-sensitive names at `0x460bf0`. Each field has a header, column types, offsets and row data (`0x3b602–605`). The spatial lookup at `0x74b5c0` selects a byte or word quadtree (`0x73d560` or `0x73d660`). Engine X and −Z correspond to the two source coordinates.

| Field | Row data | Installed values |
| --- | --- | --- |
| Rain | `0x38434` | Target and threshold pairs (0.5, 0.25), (1, 0.08), (0.8, 0.05), (0.6, 0.04) |
| Clouds | `0x37510` | (0.5, 0.25), (0.5, 0.05), (1, 0.05), (0.2, 0.05) |
| Wind | `0x38774` | Both rows contain (0.1, 0). The update at `0x753b50` also varies the horizontal wind target over time. |
| Normal Fog | `0x38858` | Three rows with second channel 200–243 and gray RGB |
| Rain Fog | `0x38a54` | Four rows with second channel 55–75 and RGB from (100, 100, 106) to (111, 128, 137) |
| Fog Blend Distance | `0x38dc4` | 50 world units |

The periodic branch at `0x73c980` uses a tick offset and wraps at 503,000 ms. To approximate the fixed-point trigonometry at `0x73c9f0` and `0x73ca50`, use phase in degrees of `seconds × 5/7 + X × 0.02`. Rain fires when `(1 − max(0, cos(phase)))²` is at or below the regional threshold. Without rain, the corresponding cloud signal is `1 − abs(sin(phase))`. The thresholds therefore measure a phase interval. Separate paths allow a fixed clock and scripted overrides through `0x73c970`. The exact startup epoch and selection of these modes across events remain unresolved.

At `0x758100`, rain and clouds approach their targets by `(target − current) × dt / τ` with τ of 1 and 10 seconds respectively (`0x904ac4`, `0x904ac8`). Rain snaps dry below 0.01 with a zero target. Positive target rain also drives cloud cover. Fog at `0x753d90` uses current rain, or cloud cover divided by three when dry. `0x74b760` blends spatial changes by distance travelled. Rockport uses a reproducible clock offset, softened rain edges and time-based smoothing. These are design choices.

## Rendering, cover and audio

- **Reflection response.** The view's `+0x36a0` moves 0.005 of the remaining distance per update toward 1 during rain or 0 when dry, with a falling cutoff at 0.05. In `0x6de300` the reflection passes depend on that value and `g_RoadReflectionEnable`. The lens pass checks `g_RainEnable` and `g_ParticleSystemEnable`. REA located `IDI_WORLDREFLECT_FX` at `0x522f08` (normal, specular and reflected texture parameters), `IDI_RAIN_DROP_FX` at `0x5610a8` (offset and alpha), and `IDI_SKYBOX_FX` at `0x56c090` (cloud scroll and intensity). These declarations do not establish the exact material equation.
- **Textures and pools.** The plain TPK descriptors, index keys and data spans agree for `InGameA.bun`'s 64² DXT3 `RAINDROP` and six 1024×512 cloud layers, `GLOBALB.BUN`'s 16² `RAINDROPPC`, and `InGameB.bun`'s three 32–64² water textures. `0x73c6b0` initializes 350 randomized entries over a 20×7×6 volume. `0x73cc80` scales the count with intensity. `0x73cdb0` updates a separate 10- or 20-drop lens pool using view motion. `0x6d4620` draws it.
- **Shelter.** `0x7273c0` loads `0x3414a`. `0x757770` queries polygon types 3, 4, 5 and 7 through `0x727480` and compares the observer's elevation against the ceiling at `+0x14`. This controls active streaks and lens emission. The installed track contains 70, 143, 178 and 8 such polygons. The reader checks all qualifying roofs, including overlaps. Roof rasterization and additional mesh cover are Rockport extensions.

## Original PC weather sound

REA inventoried all 13 files under `SOUND/IG_GLOBAL` (file list `ev_98968b321c20d346fa45a13d4e83efba12b80d0d5e9baa07cec882f7d777ed06`). REA's generic artifact inspector did not recognize ABKC. The file hashes below come from full-file REA byte analysis. The event mappings come from Ghidra and the local ABKC tables. This was a static inspection of the executable above, followed by Rockport playback tests.

| Bank | SHA-256 | REA evidence |
| --- | --- | --- |
| `FX_Rain_MB.abk` | `5f58e83bf1fef88742146978e3b2f86a49ea3fa41a102cfd47be72f4e5f36919` | `ev_49ef51ccf9bcc283dab06fef92ac37f10b84cfa6ce4e83266f0e56ba02d56f86` |
| `WIND_00_MB.abk` | `3747654957b533ceb35f9bf633805430e89712835825038a81ef6397ec86659d` | `ev_2544784e58f7b25138a92a8040c6f44589d2eb1b8207ab1040de231d01432e38` |

Ghidra 12.2 and [M5Focused.java](../../tools/M5Focused.java) recovered the following paths. The local outputs are in `target/weather-audio/seeds` and `target/weather-audio/rea-evidence.json`.

- The `CARSFX_Rain` vtable at `0x8996cc` leads to `0x4dd070`. It compares current view rain at offset `+0x28c` to 0.01 at `0x890dc4`. Above the threshold it starts a missing voice via `0x4dce50`. At or below the threshold it requests release via `0x4dcf30`. The lookup at `0x4dceee` uses the record at `0x8f0318`, whose name pointer is `0x897bb8` (`FX_Weather`).
- The wind initializer at `0x4dbb90` uses `0x8f02a0` → `0x897c98` (`FX_WIND_Weather`). The same bank has a separate `FX_WIND` event.

The [bank reader](../../crates/rockport-runtime/src/audio_assets.rs) resolves each registration through the pointer at file offset `0x38`, checks the name and event ID and follows each player's initial selector to its sound table. Each pair reads a mono EA-XA recording with two initial pitch settings. Pitches use 4096 for unity. The loop end below is exclusive.

| Registered event | Players in file order | BNKl index | Rate (Hz) | Loop samples |
| --- | --- | ---: | ---: | --- |
| `FX_Weather` (`0x53903ee6`) | 0, 1 | 2 | 24,000 | [0, 43,285) |
| `FX_Weather` | 2, 3 | 1 | 32,000 | [0, 88,079) |
| `FX_WIND_Weather` (`0x31ed1981`) | 0, 1 | 4 | 28,000 | [0, 35,135) |
| `FX_WIND_Weather` | 2, 3 | 3 | 28,000 | [0, 46,730) |

The rain module at `0x5c` uses table `0x6f8` and embedded bank `0x780`. The weather wind module at `0xb8` uses table `0x16c0` and bank `0x2080`. Rockport decodes the installed recordings in memory. Initial selectors and pitches are data from the PC bank. Their time-varying mix, the wind gain, shelter filter, loop overlap and use of rain 1 for tire wash are Rockport choices. The exact retail controller envelopes and any other weather effects in unrelated banks remain unverified.

## Tire contacts

The VPAK relocation table in `attributes.bin` resolves class `0xfb111fef` records `asphalt` and its child `wetpaved` to `0x54298` and `0x554fc`. The 252-byte layouts match. Both reference `fxtd_dr_asphalt_wet` at `0xbe78`, whose emitter list resolves to water mist, splash and sparkle. The loaded-wheel routine at `0x69da90` follows `wheel + 0xa4` and consumes surface offsets `+0xe4`, `+0xec`, `+0xf0` for spin damping, longitudinal and lateral force. These values are 1, 1, 1 on both asphalt records and 6, 0.7, 0.6 on grass. This comparison cannot exclude an indirect override in other code. No dynamic road-friction change has been demonstrated.

With `NFS_MW_ROOT` set, run `cargo test --offline -p nfsmw-formats --lib weather -- --include-ignored` to check quadtree decoding, malformed links, clipping, ceiling boundaries and an installed location. The tests exercise the data reader. Visual parity, original-game runtime timing and handling under every event condition require independent gameplay evidence.
