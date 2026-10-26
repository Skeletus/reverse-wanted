# M5 vehicle audio: native executable evidence

**Updated interpretation:** see the [BMW mapping audit and active CAR66
integration](vehicle-audio-bmw-mapping-pass.md). The engine bank previously
isolated in this report now drives eight original players. Globals914618/914620
form a dynamic resource-selection array; the old debug-override interpretation
is withdrawn. Original spatial/filter/whine dependencies remain incomplete.

Target: installed `speed.exe`, SHA-256
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
The installation was read only. These are static observations, not a recording
of the original process executing. Every `vehicle-audio-native-*/*.txt` export
contains its source identity, bounded function body, pseudocode, assembly and
decoded-seed references. Raw pointer matches are candidates until decoded.

REA opened and identified this exact image with the Ghidra provider. A focused
regex string search timed out after 300 seconds. No repeated whole-program
analysis was requested. REA was closed successfully. Equivalent source-bound
string inventories and explicit-seed standalone Ghidra runs were retained.

## Ownership, selection and update

| Original routine/table | Verified role |
|---|---|
| `8efae0 -> 4f7cf0 -> 899494` | `CARSFX_Skids` registry, 0x48-byte factory, vtable |
| `8efb40 -> 4f7ec0 -> 8995c8` | `CARSFX_SingleGinsuEng`, 0x90-byte factory, vtable |
| `8efb50 -> 4f7f30 -> 899610` | `CARSFX_DualGinsuEng`, 0x90-byte factory, vtable |
| `4f5ce0` | Shared Ginsu component initialization; two source/synth/workspace/voice groups at +54 and +6c, stride 0x18 |
| `4f2bb0` | Allocates/binds the component controllers selected by owner mask |
| `4f2c60 -> 4d9090` | Connects declared dependencies, sorts controller list by original type ordering |
| `4e4fd0` | Binds incoming vehicle audio cache, chooses single/dual engine based on component presence; reads engineaudio node from cache+214 |
| `4d91d0` | Runs each active component/controller update(v24) then output(v30), passing the supplied elapsed time |
| `4e52a0` | Guarded owner update path into 4d91d0 |
| `4b15e0 -> 6e9e40 -> 6a4040 -> 694700 -> 694160` | Vehicle-to-audio snapshot acquisition, SoundRacer provider dispatch and cache population |
| `4cbcd0 -> 4c40c0` | Audio manager startup, 0x1c-byte EAXSND8Wrapper, SDK initialization and output-rate/buffer configuration |

`4e4fd0` reads the cache+214 attribute node with `452430`, resolves class
`50eab0e6` through `456050`, then binds EAXCar+d0 with `45a760`. Its resulting
layout is EAXCar+d8. `4b9cd0` substitutes the first resident resource key on one
owner-vtable route; other traced owner routes bind the ordinary cache directly.
The recording's active resource key was not observed. The asset-side selector was subsequently closed through
`4c9cb0 -> 4d5a90 -> 4d21f0/4d5a10/4d23f0`: both BMW pvehicle engineaudio
arrays have one element, so ordinary selection resolves TVR node799fb9ea.
The named BMW LagSeca node exists, but is not selected by these ordinary
references. See the asset evidence for that distinction.

`4d91d0` keeps pause-dependent owner elapsed values via `4ae8b0`; it still
passes its supplied parameter to the ordered v24 calls. This establishes the
dataflow, not yet a complete original update-rate or pause contract.

The original controls are separate from physical simulation. The important
types are Wheel(1), Shifting(2), AccelTrans(3), Engine(4), HybridMotor(5),
Tunnel(6). `4dc5a0` binds Engine at Ginsu+38, HybridMotor at +40, Tunnel at +44,
Shifting at +48. HybridMotor, rather than raw road speed, supplies Ginsu RPM.

## Engine pipeline

Ordinary route:

```
vehicle audio snapshot cache+1dc / +1e0
  -> SFXCTL_Physics 4c8740
  -> shared owner +64 control RPM / +60 throttle-percent
  -> SFXCTL_Engine 4bc420
      -> 4bc870 control RPM; 4b4080 throttle history
  -> SFXCTL_HybridMotor 4c5900
      -> 4b4ca0 RPM-difference history
      -> 4bd650 dual-source gains
      -> 4b4dd0 engine modulation gain factors
  -> CARSFX_DualGinsuEng 4ee3e0 -> v40 = 4eea00
  -> Ginsu source/synth +54 / +6c
```

`4c8740` ordinarily maps the incoming normalized RPM by `x*9000+1000`. This
audio control domain must not be confused with the actual crank RPM. The
upstream writer `694160` calls Engine404020.v4 (`6a03a0`, native filtered
display RPM at Engine+180), then computes
`clamp((filteredRPM-idle)/(limiter-idle),0,1)` using engine attribute +5c/+58.
This is the verified host input adapter, and uses no road-speed estimate.
`4c5900` clamps the Engine.v44 control value to [1000,10000], multiplies
`(value-1000)` by original f32 `38e90453` (1/9000), and maps to engineaudio
layout floats +98/+9c. These can differ from the GIN header's min/max RPM.

`4b4ca0` normally feeds the change in owner+64 into a four-entry moving average
at Hybrid+84; `653b10` adds to/subtracts from its rolling sum. Hybrid's
constructor `4b4a20` fills this history with zero using `653bb0`, including
all four entries from the start. Scripted shifts/AccelTrans branches can
select other differences; they are explicit remaining dependencies.

`4b4b60` builds a five-key envelope at Hybrid+44 from the engineaudio layout:

```
(0, 0)
(uint(+60), 0)
(min + (max-min)*float(+58), 1)
(max - (max-min)*float(+50), 1)
(uint(+4c), 0)
```

The sample routine `653790` is a clamped piecewise linear lookup. The duplicate
or near-zero X span fallback averages the two Ys using epsilon at 896abc.

The ordinary dual-layer part of `4bd650` is not a generic throttle crossfade.
Let `a=clamp(abs(mean4(deltaControlRpm)+10)/float(+78),0,1)` and
`d=clamp(abs(mean4(deltaControlRpm)+10)/float(+64),0,1)`. Let
`t=clamp(filteredThrottlePercent/35,0,1)`, and `R` be the envelope at mapped RPM.

```
accelerationLevelTarget = lerp(sparse field 38afe02e,
                               lerp(float(+7c),float(+90),a), t)
decelerationLevelTarget = R * lerp(float(+48),float(+80),d) * (1-t)
```

Normal branch levels slew by original ±0.2 per audio update. Gains then use
the unsigned asset amplitudes +74 (acceleration), +5c (deceleration), and
Engine+d0 scaled by original f32 `38000100` (1/32767). Integer output gains
slew by ±7000 per update, then `4b4dd0` applies Engine+108. Selected original
transition states bypass the slews. The exact state selector and modulation
factor cannot be replaced by invented timers. Additional +38 AEMS/sweetener
output and RPM/sputter modulation remain isolated from the ordinary port.

Engine+108 is an audio modulation envelope, **not the physical clutch
fraction**. `4bc6a0` gates its .15 target on RPM above 9800 and additional
gear/state tests, alongside the RPM oscillation in `4bc870`; this is consistent
with limiter/sputter behavior. Ordinary integration supplies 1.0 and leaves
this extra path isolated until the state semantics are verified. Actual gear
changes still change engine audio through the simulated RPM.

`4eea00` applies packed spatial gain and reduces the layer gain to [0,127]:
`clamp((gainQ15 * spatialQ15) >> 23,0,127)`. At requested RPM below source
minimum, sample position uses the minimum and the voice pitch ratio is
requested/minimum. Voice pitch also receives the recovered spatial/Doppler
factor. Stack arguments matter: SDK `81e469` dispatches the synth callback;
it is not a simple pitch setter. `81e4be` receives the fixed-point pitch.

Ginsu's RPM-to-seek table interpolation is `4e1350`; source parser `4e1280`;
synth constructor `4e8be0`; setup `4e1c10`; workspace initializer `4e8ca0`;
phase-splice processing `4e17f0`. These lower-level routines are documented
with the playback integration. `4e1ba0` was an exploratory mid-function seed
and is explicitly rejected as an independent original entry point.

## Tire pipeline

`SFXCTL_Wheel` factory `4c4a70` constructs via `4bb2e0`, vtable `896b24`.
`4c4b90` reads four 0x44-byte wheel cache records beginning +bc. Per record:

* raw +0 and +4 are scaled by 200 and 81, respectively, clamped to ±1023;
* raw +c (absolute grip loss, not angular velocity) is retained separately;
* raw +3c normal load runs through an original load curve into [0,1023];
* raw +10 is the wheel contact/activation gate;
* contact grouping and aggregation retain original record indices.

The source/cache bridge is now closed: Suspension interface vtable8abac8,
v30=`6a94f0` reads wheel+f0 slip velocity; v34=`6a9510` reads wheel+124 slip
threshold; v38=`6a9530` reads wheel+130 lateral velocity; v4=`6a94b0` reads
wheel+110 grip ratio; v18=`6a9550` reads wheel+d4 normal load; v24=`6a9650`
tests wheel+78 >0. `694160` permutes native ordinals into cache indices
[0,1,3,2], applies a ±(slipThreshold*.2) deadzone to longitudinal slip,
negates lateral velocity and stores `1-gripRatio`. These are the existing
native Rust tire fields, not steering-key surrogates. `885850` initializes
the global load curve from source words8ee6b8/bc: 4000..10000 N maps to
0..1023. Static zeroed global data alone would give the wrong denominator.

Wheel contact flags group cache0/3 and cache1/2; the skid packet uses their
union as an all-airborne gate. Signed slip/load averages separately use
cache0/1 and cache2/3. The grouping must not be interchanged.

`4ed9b0` populates a 0x5c-byte AEMS parameter structure. It includes packed
gains/pan, a surface-class selector (attribute d377b339, clamped 0..5), selected
wheel measures and pairwise averaged signed slip channels/loads. Its output
calls `83179c(handle, params+4)`. The `4dbdb0` registration uses descriptor
`9147dc` and `831a8a`; the latter delegates to `831714`. Original tire event,
gain, pitch and sample choice are in the ABKC compiled controller, not a new
steering-key or guessed slip-threshold rule.

Packet word5 is a pitch ratio in Q12, not a second pan parameter.
`4ea620` sign-extends the source spatial-controller packed low16 cents,
calls `4e4060`, multiplies by4096 and truncates. `4e4060` starts at1.0,
splits octaves at1200cents and looks up100-cent/remainder tables at
8f1d54/8f1d88. Thus packed0 produces exactly4096, the neutral pitch expected
by the bank graph. The centered host listener uses4096 explicitly; the
original dynamic packed spatial-controller producer is still unresolved.

`68d340`/`68d540` supply additional front/rear lateral-motion ratios to
cache240/23c. The denominator is rigid-body speed through `6711b0`; front
also checks lateral velocity against steering direction. Their IVehicle.v90
gate remains unresolved. `skid_motion_ratios` ports both routines with
that gate exposed as an input. Any host signed-speed substitute remains an
explicit adapter. The front ratio requires mean lateral velocity times
mean front steering(in turns) <0. Both require body speed>1 and gate>0,
then return min(abs(mean lateral velocity)/body speed,1). Their packet output truncates and clamps
the 0..1 ratio to an integer, unlike the scaled main slip channels.

`4e68e0` supplies three control magnitudes derived from signed slip pairs:
two immediate max(abs(channel0),abs(channel1))*32 values clamped to Q15,
one slew-limited by ±500, and their combined magnitude slew-limited by ±3000.
This routine does not itself identify audible tire samples.

## Native Rust kernel boundary

`crates/nfsmw-drive/src/audio_native.rs` ports the ordinary dual HybridMotor
layer controller, normalized RPM bridge, wheel bridge and 22-word skid packet.
It takes the original normalized RPM,
throttle-percent, Engine+d0 gain, Engine+108 modulation gain and original
smooth/bypass branch selection as explicit inputs. It does not change any
physical vehicle value. Host snapshot adapters, update cadence, additional
transmission/sputter states, positional mixing and callback resampling are
separate integration responsibilities and must be reported independently.
The centered host listener supplies explicit spatial gains/pan. The skid
player-kind expression is `(byte904ff9 !=0 || int9b0894 !=0)`, originally
evaluated in `4dbdb0`; its global-state meaning remains unresolved. A host
kind0 default must be described as an adapter, not recovered runtime state.

Seven standalone Rust regression tests cover source RPM normalization, the
asset-specific gain endpoints, original four-zero RPM history, five-key
envelope, wheel/cache permutation and pairwise averages, tire-derived
deadzone, all-airborne clearing, and the motion-ratio direction/gates. The
packet tests also assert neutral Q12pitch4096. They pass without reading/changing
the playable physical vehicle. The integrated test report is separate.

No original-game runtime values, audible parity, or matched scenario measurements
are established by this static ledger. Recording controls were manual Q/E,
not automatic; automatic audio comparisons require new matched evidence.
