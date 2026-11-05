# Original particle emitter and renderer evidence

Current status: the declared glasstrail1 group has an installed-profile loader, original texture loader, bounded runtime particle adapter and renderer transport. The fourth original profile is retained and explicitly suppressed by its nonpositive native rate. The two storefront sources emit no marker-based particles directly; fragments2..5 can emit on their own qualifying IMPACT_1 transition. Current limits are documented in FIDELITY-GAPS.md: host timing/seeds/numerics/axis adaptation, native priority eviction, alpha-test and original-game comparison. The chronological findings below include historical gates; later closure sections supersede them.

Scope: original `speed.exe` SHA256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. Read-only bounded Ghidra 12.1.4 disassembly/decompilation and installed attributes. These findings do not by themselves establish rendered parity. Raw exports and attribute snapshots are in `native/particle/`.

## Selected minimal profile

The sequence effect `hitdust1` resolves through Effects to emitter group `A6D64AC8`, whose sole class `B30B18AF` emitter is `746D82D5`, original name `emmisc_glassmed_dust1`. `glasstrail1` and `dustfall_lg1` contain additional emitters; they must not be replaced by this one profile. `emitters.json` preserves seven referenced emitter layouts and `schema.json` preserves the class fields without guessing field names.

## Registration and lifetime

`50C260` iterates the group's 12-byte references, verifies them with `4560D0`, constructs each emitter through `50C160`, and links it to the group. `50BEF0 -> 503AF0 -> 4FD750` caches its original dense configuration. `4FE5E0` computes two cubic coefficient matrices from four original samples, not arbitrary fade curves.

`4FF190` is an emission state machine (states 1..6): initial, delay, active interval, inactive interval, continuous emission, and finished. Dense `F4` supplies initial delay, `B8/CC` active interval base/random range, `D8/D0` inactive interval, and `112` or instance flag `0x400000` selects termination after the active interval. `113` optionally randomizes initial delay. Selected hitdust1 has delay 0, active base 0.1, inactive base 3.9, both random ranges 0, and all bytes `110..114` zero. Thus the dispatch instance flags are essential: the asset alone does NOT prove a one-shot emission lifetime. `50AF90` runs this state machine and passes adjusted time plus group strength to `509B30`.

`509B30` spawns particles, rejecting strength outside the emitter range. Dense `C4=100` is emission count coefficient for this profile, multiplied by strength and the effective emission time. Fractional emission is accumulated in instance `+10` when integer count is zero. It uses the original seeded random helper `45D9E0`; precise PRNG replay is a separate validation dependency. Global ordinary particle cap is 1024, with flag-dependent allocation/eviction in `509710`.

## Particle motion and visual evolution

`508C30` updates actual particle instances. Their position is `+50..58`, velocity `+10..18`, acceleration `+30..38`, packed color `+08`, size `+0C`, remaining lifetime unsigned short `+68`, rotation unsigned short `+6A`, and animation fields `+6C..6F`. Lifetime is quantized in units of 1/1024 second, with expiration before integration when remaining time is not greater than this tick's quantized decrement.

For the selected emitter, base particle lifetime `BC=1`, variation `E8=0`, drag `A8=0.45`, gravity `108=0.5`. The native update applies velocity scale `1 + max(-1, -length(v)*drag*dt)`, then subtracts gravity*dt from native Z (or applies stored acceleration if gravity is zero), then integrates position with the updated velocity. No rigid body or BMW collision is performed in this path. Color alpha threshold can retire particles earlier; this profile's threshold byte `110` and keep flag `111` are zero.

Size/rotation controls come from dense `40` and `20`; key times from `50`. `4FE5E0` scales size by 0.5, rotation degrees by 182.04444885 (65536/360), times by 1/3, and calls `45EA70` to solve coefficients. Color samples are dense `AC`, `E4`, `B0`, `B4`; `4FE540` converts bytes high-to-low to normalized floats. Update evaluates cubics using normalized age `1 - remaining/(base_lifetime*1024)`. Rotation combines curve value with the seeded starting rotation and per-particle parameters. Raw assembly is authoritative where Ghidra's implicit x87 stack values obscure a conversion.

## Rendering path

`503D00` iterates active group/emitter particle lists. It reads dense `+98` and calls `503400(key,1,0)` for the original texture. For hitdust1 this key is `0384C271`; the adjacent `+9C=17` is used as a per-type counting index (plus 2), not proven to be an atlas frame.

View basis is obtained through `6BCC00`. `6CEEE0` starts the textured batch, `4FEF50` derives particle basis, `6C1160` submits particle geometry, and `6DA2F0` finishes. Dense `C8 !=0` additionally calls orientation helper `4FDFE0`; selected hitdust1 has C8=0 and uses the ordinary camera-facing branch. Atlas animation reads dense `90..95`; selected profile has these zero, so it is not an animated tile sequence.

## Historical implementation gates (subsequently narrowed)

The above identifies the original update and draw chain, but a full renderer must still validate the exact billboard vertex/UV packing and material blend state, resolve and decode texture `0384C271`, preserve the instance dispatch flags defining one-shot behavior, and test original coordinate units and deterministic random sampling. Do not draw a generic smoke sprite and label it native fidelity. The invalid tentative seed export `0x509000.txt` starts inside `508C30` and is explicitly superseded by the correctly bounded `0x508c30.txt`; it is not evidence.
## Verified ordinary billboard packet

`4FEF50` rotates camera right/up around the view forward axis by unsigned rotation `+6A * (360/65536)` degrees, then scales both vectors by particle size `+0C`. `6C1160` writes four 24-byte vertices `(x,y,z,packed_color,u,v)` in this order: `P+R-U`, `P+R+U`, `P-R+U`, `P-R-U`. For a nonanimated particle, spawn initializes packed UV bounds `+60=0`, `+64=FFFFFFFF`; the resulting UVs are `(1,0),(1,1),(0,1),(0,0)`. Each unsigned UV component is multiplied by `1/65535`. This is concrete original geometry, not a generic sprite approximation.

`6CEEE0` disables Direct3D render state 14 (ZWRITEENABLE) for the batch; `6DA2F0` restores it afterward. Blend/material state still needs the texture setup consumer `6C6CC0` and final flush `6C1010`. The ordinary billboard geometry/UV gate mentioned above is now closed; material, texture availability and emission dispatch flags remain separate gates.

## One-shot dispatch closure

The upstream `786C40` call to `50C7B0` ORs instance flags with `0x400000` (see `audio/exports6/0x786c40.txt`). This closes the selected hitdust1 one-shot contract: the active emission interval is 0.1 seconds, after which state 6 ends emission; the 3.9-second inactive interval is not repeated on this dispatch path. Spawned particles have their independent one-second base lifetime and may retire sooner from alpha. The group must not keep emitting for the sequence three-second duration.
## Material dispatch

`6C1010` binds 24-byte vertex stride and the quad index buffer, enables alpha blending (D3DRS 27), selects RGB color-write mask 7 (state 168), and issues indexed triangle-list draws (primitive type 4). It does not force additive blend for ordinary flags 0. `6C6CC0` delegates texture state to `6C68B0`; texture descriptor byte `+56` selects blend: 1 -> SRCALPHA/INVSRCALPHA, 2 -> SRCALPHA/ONE, 3 -> ONE/INVSRCCOLOR, 5 -> DESTALPHA/INVDESTALPHA, 6 -> DESTALPHA/ONE. Thus native particle blend comes from the original texture descriptor and must not be guessed from emitter appearance. Byte `+55` additionally affects alpha testing; exact installed texture descriptor still needs joining to the resource decoder.
## Selected profile initial motion

For hitdust1, the directional-speed branch is *not* taken: `F0 - F0*100 = 5 - 5*1 = 0`. The subsequent vector branch has zero dense vectors `00`, `30`, `70`, `10`; source-velocity coefficient `EC=0`. Initial velocity and acceleration are therefore zero. Position is sampled in a unit cube (`60=[1,1,1]`), centered by half its extent, plus zero local offset (`80`), then transformed by the emitter matrix. Starting rotation samples the original `A4=359` degree range centered at zero. The particle subsequently falls under native gravity 0.5; it must not receive an invented outward burst. The original color and size curves create the visual expansion.
## Source versus fragment marker scope and impact dispatch

The streamed source interface vtable `8A9DD8 +40 ->66ADE0` returns `interface+24`, namely original source owner+58 collision record. `620C60` passes this record and its aggregate pointer+2C to `66A6A0`. The latter scans only signed child_link+1E through unsigned child_count+16 (48-byte records), matching record+28; it neither scans the complete aggregate nor recurses. The two storefront roots have link1/count7. Effect marker732CA00F at records8..11 is therefore absent from the *source* action lookup. Source particle actions must not emit there.

This does not mean the complete breakage has no particles. Fragment `glass_frag` has its own `glasswindow_frag_seq` (A82F4FCB), with IMPACT_1/EXPLOSION transitions. Parts2..5 each own one child effect marker at records8..11. Their separate sequence can therefore emit glasstrail1 upon a qualifying subsequent contact; it must not emit automatically at fragment creation.

The same Smackable constructor688660 installs collision observer owner+BC vtable8AA5D4 ->6772C0, and registers it at688E62 through6FBE80 if the original dense+C sequence-name string is nonempty. glass_frag denseA102352+C is a relocation to A5916 `glasswindow_frag_seq`, so that guard succeeds. `6772C0` requires a live sequence connection (owner+2C virtual74=687010) and contact vector+20 length strictly greater than1. It forwards magnitude, contact kind and other-body identity to669E30. Kinds1/2 scale magnitude by0.0223698634654, kind3 by0.1; kind1 additionally requires a valid other body. `669D70` clamps normalized strength to[0,1], computes truncate(strength*6)+1, and dispatches that many indexed impact events through768C00 and645A40. Table905D28 entry0 is4867478B (IMPACT_1). Thus the first event is included whenever this path qualifies, independently of the old contact-release threshold150. Contact-kind semantics and packet producer still need matching to host collision events before claiming exact end-to-end dispatch fidelity. Raw source and fragment lifecycle remain separate.
## Installed textures and host adapter

The active PC draw path is503D00 (called at6DF4BB). The initial GLOBALB3BD00 atlas match was not the active PC texture resource: actual key0384C271 is FX_SMK06_BLEND in GLOBAL/InGameB.bun / InGameC.BUN. Other glasstrail1 keys8AA12C5F andC9678BA8 resolve GLASS01_BLEND_ANIM andSPARK02_ADDITIVE. The bounded loader in `rockport-assets/destruction_particle_textures.rs` verifies the original32/128-pixel resources and descriptor modes. Smoke and glass use source-alpha/inverse-source-alpha; sparks use source-alpha/one. Do not apply additive blending globally.

`rockport-assets/particles.rs` reads all four exact B30B18AF dense records from their installed group. `rockport-runtime/environment_particles.rs` is an isolated host adapter, with original parameterized emission, seeded xor/shift random algorithm45D9E0, curves, movement, lifetimes and billboard packet output. A qualifying fragment event resolves its original marker before calling `spawn_glass_owned`; movement never applies forces to the BMW. Stop/session reset clears the adapter; sector ownership removes its emitters and particles. Limits are1024particles and500emitters; the host refuses additional requests instead of reconstructing all native priority eviction policies.

The fourth original emitter2C6FC730 is retained in discovery but produces no particles under the recovered native rate expression:509BDF loads strength*C4,509BF5 loadsC0, and509E3B/509E3D (`D8 C9 DE E9`) computes rate*(1-C0). Its C0=100 yields a nonpositive count. The adapter counts this as `suppressed_nonpositive_rate`, rather than changing its original value or replacing the resource.

Explicit fidelity gaps remain: host per-event seed ownership replaces the original global seed schedule; float/trigonometry and polynomial evaluation do not promise x87/lookup-table bit parity; axis/matrix adaptation must be visually checked against original footage; fixed120Hz lifetime decrement truncates1024/120 to8nativeunits, so a nominal1024-unit particle survives128hostticks rather than exactlyonehostsecond; native priority evictions and full view-culling are not reconstructed. These are isolated integration choices and measured parity is not claimed. The native lifetime/curve constants and original textures must remain distinguishable from those host choices.
