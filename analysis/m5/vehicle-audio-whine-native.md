# M5 forward whine: native component audit

Original executable SHA256:
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
The installed executable/assets remained read-only. This pass used retained
SHA-bound exports and bounded standalone Ghidra seeds; the parent owns the
current REA status and audible stem comparisons. No original process was
launched, and this static audit does not identify an MP3's vehicle/recording
configuration from its filename.

## Positive result: separate CAR_TRANNY bank

The ordinary dual-Ginsu engine owns a second compiled audio bank that the
previous playable mix did not instantiate. It is **CAR_TRANNY**, not the
limiter sweetener and not the reverse-only CAR_WHINE.

`4f7f30` installs dual vtable899610. Its initialization v1c=`4dc650` calls
v34=`4ee1c0`. The latter first initializes Ginsu and the main CAR packet at
component+28. At4ee2ef..4ee30d it independently tests source cache+228==0
and selected engineaudio layout byte+a3!=0. If both hold, it allocates0x28
bytes and registers descriptor914814 with9 parameter words. Descriptor8f0260
points to ASCII897d08, **CAR_TRANNY**. This is separate from descriptor8f0248
(CAR),8f0250(CAR_SWTN), and8f0258(CAR_WHINE).

Installed BMW pvehicle4e085fb3 selects engineaudio799fb9ea. Its original
layout+94 is66 and byte+a3 is1. `4ee1c0` clamps the transmission bank index
to0..60, therefore the selected CAR_TRANNY packet uses60. This clamp differs
from the main CAR packet's0..99 bound. The installed dedicated resource is
`SOUND/ENGINE/CAR_TRANNY.abk`; its compiled controller and sample mapping
must establish audible behavior before any claim about exact whine parity.
Asset details are in `vehicle-audio-whine-assets.json`.

Cache-role gate provenance is the already recovered player identity route:
SoundRacer factory6b4c20 calls IVehicle.v58=`6880b0` and converts its return
to boolean. That second constructor argument passes through6b4b10/6b45c0
to creation packet+c. `4caef0` passes it to4c9cb0, which stores cache+228 at
4c9db7. The retained local participant route6f2850 sets vehicle creation
packet+10=0; Vehicle689020 stores it at owner+140, and6880b0 reads that field
through the IVehicle interface. Role0 also selects the existing type2 player
audio manager. Exact original single-player/video runtime state remains
unobserved; the independent playable local player uses this explicit route.
Do not infer role0 merely from the BMW name or treat6b45c0's incomplete
Ghidra prototype as a literal-zero constructor argument: its assembly RET8
and `[ESP+40]` read preserve the caller's role.

## CAR_TRANNY packet and physical source

`4dc290` dispatches v38=`4ee3e0`. Its complete function body ends4ee816;
the secondary block is4ee681..4ee80e. It writes the following packet, with
indices relative to bank instance+4:

| Word | Original producer | Native bound |
|---|---|---|
|0|Construction-only engineaudio layout+94|0..60|
|1|trunc(source cache+a4 *15.0)|0..10000|
|2|Source spatial packet+4 high15 bits|0..32787|
|3|Source spatial packet+0 low16, or0 if panning disabled|0..65536|
|4|4ea620(source spatial packet+8 low16)|−16383..16383|
|5|Source spatial packet+8 high15 bits|0..25000|
|6|SFXCTL_Tunnel+cc|0..32767|
|7|SFXCTL_Tunnel+d0|0..32767|
|8|1 if bound SFXCTL_Shifting+38!=0, otherwise0|0 or1|

Cache+a4 is vehicle linear-speed magnitude, **not engine RPM**. `4b15e0`
calls402240 with its linear-velocity vector pointer at+20 and stores the
result atcache+a4; the same vector feeds cache50/54/58. Native constant897dec
is exactly15.0 (f32bits41700000). The packet's second word therefore changes
with actual velocity and survives engine/throttle changes independently of
the Ginsu engine-control RPM. The asset worker retains the pointer/units
closure alongside `vehicle-audio-assets-rpm-bridge/0x4b15e0.txt`.

`4ea620` sign-extends the packed low16 signed cents, evaluates4e4060's original
cents-to-frequency tables, multiplies899088(4096), then truncates. Packet4
is the resulting Q12 ratio: centered-listener cents0 yields4096. Passing4096
as the cents input would be incorrect. Centered pan, unity Doppler, original
constructor tunnel defaults and centered filter/gain remain explicit spatial
adapters until their dynamic scene producers are reconstructed.

Tunnel constructor4b5440 explicitly initializes+cc=0 at4b54ab and+d0=0
at4b54b1. Thus the centered/open-air update supplies packet6=0,packet7=0;
the native construction-only packet7=32767 is overwritten on the first
parameter update. The separate initial value is not a reason to invent a
nonzero ongoing tunnel effect. Retained export
`vehicle-audio-whine-speed-source/0x402240.txt` additionally confirms the
velocity length helper contains only component products, addition and FSQRT,
with no unit conversion or hidden multiplier.

Secondary gain word2 does not consume Hybrid+74, Engine+ec, the main bank
gain or Ginsu acceleration/deceleration gain. Hybrid+74 is instead placed
in main CAR packet word25 by4ee3e0 and multiplied by Engine+ec in4b4dd0.
That is the separate limiter/sweetener branch. Treating all secondary audio
as that branch would incorrectly suppress CAR_TRANNY during ordinary driving.

Construction initializes `[bank,0,0,0,0,25000,0,32767,0]`. Initialization
registers the compiled graph, parameter updates call83179c, and shutdown
v2c=`4dc670` stops the native instance through831782, frees it through831682,
and clears component+30. Its lifetime belongs to the dual engine component;
there is no recovered requirement to recreate it on every shift. Parent
pause/reset transport remains explicit host behavior. The graph uses the
existing recovered AEMS20ms clock; exact original owner parameter-update
wall-clock frequency is still unresolved.

## Turbo/supercharger route is excluded for the installed BMW mapping

Independent forced-induction audio exists, but its installed BMW gate is
negative. CARSFX_Turbo descriptor8efa68 has name898310, factory4f7a60,
constructor4f55b0 and vtable899388. `4da260` binds eligible car owners and
points component+58 at owner+f8. `4da210` binds the Shifting(type2),
Engine(type4) and Tunnel(type7) controllers.

`4e4fd0` selects owner+f8 from pvehicle field0e9bfb66's16-byte rows, using
7f440672 and cached pvehicle layout+44 to choose a tuning stage; the reference
class is55624a85. The global9142a4 path can reuse a previously established
owner profile; no original runtime value was measured here. For all installed
BMW model owners the static selected array has one default roweec2271a, so
the tuning-stage choice cannot select an SC profile.

`4f3580` resolves this selected key at4f35a7, compares it toeec2271a at4f35ac,
and writes component+8=false then returns at4f35b3..4f35b8. Normal update
`4ecf40` exits immediately when that byte is false. Loading/locating a generic
Turbo/SC bank is therefore not evidence that the untuned BMW plays it.

For non-default profiles only, this original component uses Engine.v4c audio
throttle around a20-percent gate (constant8efa64), a per-update spool variable,
profile-controlled decayfdf3bc20, audio-control-RPM-dependent caps, a release state
machine and FX_TURBO_01's six-word graph packet. Physical induction class
c92a0142 is distinct and contains no sound-bank reference. These recovered
branches are retained as evidence, not silently enabled for the BMW.

## New isolated native module and limits

`crates/nfsmw-drive/src/audio_tranny_native.rs` implements only the verified
creation gate, original initial packet and complete nine-word update. Inputs
separate linear velocity, selected bank index, original audio shift state and
explicit spatial context. It performs no allocation and changes no existing
engine/physics code. Three standalone source-backed regression tests pass:
creation/initial words, velocity-length conversion and independent gain, and
the native asymmetric integer caps. Runtime integration and audible captures
are owned by the parent; this report alone does not claim they have passed.

The compiled CAR_TRANNY graph's sample selection, gain/pitch outputs and
observed tone remain separate evidence. Original global profile residency,
dynamic listener/scene filtering and exact original owner cadence remain
limits. The earlier reverse-only CAR_WHINE finding is preserved. No arbitrary
tone generator, SC asset substitution, pitch factor or engine EQ is justified.

Rejected exploratory entries4d0580 and4d87d0 began inside larger functions;
their first-batch exports remain in the evidence set but were not used as
function evidence. Proper packet constructor4d8720 and the complete exported
Turbo entries establish the claimed call semantics instead.
