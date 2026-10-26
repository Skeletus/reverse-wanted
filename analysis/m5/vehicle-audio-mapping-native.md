# M5 audio mapping audit: native selection and omitted bank layer

Source `speed.exe` SHA256
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
Static source evidence only; no original process execution or cache capture.
The installation stayed read-only. This pass reused existing exports and
added bounded standalone Ghidra entries in `vehicle-audio-mapping-native-*`.
The adjacent evidence index hashes each new pseudocode/assembly export.

## Selection and vehicle identity

`6b45c0` takes the vehicle owner's v44 attribute reference, extracts its node
pointer at+4 and supplies it in the audio creation packet at+4. `4caef0`
constructs a temporary reference from this raw pointer using `452380`, then
passes that same node into cache constructor `4c9cb0`. At `4c9d25`/`4c9d75`
the first constructor argument feeds `4ab1c0` at cache+200. That wrapper
calls `452380`; it preserves the incoming node rather than choosing a
name-specific BMW variant. Class/lookup operations elsewhere can still
resolve inherited attributes; this does not prove all upstream spawn routes.

`4c9cb0` queries `f1f5fbc7` and `07a7a3e5` before its audio selector. Their
exact hash preimages are `engine` and `transmission`: they provide physical
RPM attributes and maximum logical gear, not separate exhaust sound layers.
`50eab0e6` is `engineaudio`. Selector `4d5a90` queries this array on the
incoming pvehicle reference, `4d21f0` obtains its count, `4d5a10` bounds the
tuning index, and `454810` retrieves its element. `4d23f0 ->456cb0` reads
the serialized reference class from+0 and node key from+4, resolving the
node through `455bc0/455960` when the cached pointer at+8 is absent.
`452430` returns the resolved key and `456050` selects class50eab0e6 into
cache+214. `4e4fd0` consumes cache+214 into the audio owner profile at+d0.

`4edfd0` directly reads selected profile layout+2c and+c for its two GIN
resources. They are the acceleration/deceleration layers used by dual Ginsu,
not independent engine-versus-exhaust references. The asset audit independently
enumerates installed pvehicle children and available carriers. A model or
profile filename alone is not evidence that it is selected at runtime.

## Correction to the previous global-override interpretation

The former ledger called914620/914618 a debug override. That label was
unsupported and is retracted. Native instructions establish a dynamic array:
914614 allocator vtable,914618 data,91461c capacity,914620 count.
`4f9020` constructs lists of selected engineaudio keys, updates this array
at4f9439..4f945a and records substitution pairs through `4ebd10`.
`4f3200` removes matching keys; the shutdown path around4f315f..4f31a4
empties and frees the array. This is resource/selection management, with
several branches depending on cache+228 roles and global state.

`4b9cd0` uses the first array key when count>0, resolves class50eab0e6 into
cache+214, then calls `4e4fd0`. This function is the v0c override of vtable
896ff8, installed by4b9c90/4c3c1a. The previously inventoried899090 and
896a60 vtables instead call `4e4fd0` directly. A static base pvehicle
reference is therefore not universal proof of every owner/LOD's final cache.
No runtime was captured in this pass, so the actual first array key for the
user's recording is unknown. This is not grounds for choosing another asset
by filename. It narrows the remaining dynamic-selection uncertainty.

## Original dual Ginsu includes a third, AEMS bank layer

Factory `4f7f30` installs vtable899610. Its v1c=`4dc650` calls v34=`4ee1c0`.
The owner initialization loop at4e5264..4e5270 invokes this v1c. `4ee1c0`
calls GIN initialization `4edfd0`, then unconditionally creates/registers
a0x6c-byte CAR_ENGINE instance using descriptor914824 and8f0248.
The 26-word packet starts at instance+4. Resource initializer
`4e8a40` (dual v18) explicitly stores component+2c=1 at4e8a46. `4ee1c0`
copies it into packet p12. This mode1 is the original ordinary resource
state, not SKID's player-kind0 adapter or a guessed driver-role enum.
The selected engineaudio layout+94
supplies the bank index (TVR66). The secondary instance at component+30 has
its own cache+228/profile+a3 guard; that guard does not protect the main bank.
The dual v28=`4dc290` dispatches v38=`4ee3e0`, which updates its packet
alongside v40=`4eea00` GIN playback. Its v24=`4dc220` is an empty RET4;
it must not be mistaken for the audio output update path.

The previous ordinary Rust mix omitted Hybrid+C0/Hybrid+38. Original4bd650
computes it independently of the GIN acceleration/deceleration levels.
Writing V for the recovered RPM envelope, A/D for acceleration/deceleration
rate factors, and T for filtered-throttle/35 clamped0..1:

```
coast = (1 - V) + V * lerp(profile+8c, profile+88, D)
C0target = lerp(coast, lerp(profile+68, profile+70, A), T)
volume = trunc(lerp(uint(profile+44), uint(profile+84), T))
bankGainTarget = trunc(volume * (Engine+d0 /32767) * C0)
```

C0 uses the original per-update ±.2 slew, then bankGain uses ±7000. `4b4dd0`
applies Engine+108 modulation to all three gains, including this bank gain.
Hybrid+74 is a different sweetener: it is multiplied by Engine+ec, whose
ordinary state is0. Its silence does not imply that the main bank is silent.

The new native output exposes `auxiliary_q15` and filtered throttle. Golden
TVR controls at normalizedRPM.5, gain32767, ordinary modulation1 settle to
auxiliary23275 at full throttle and2320 while coasting. This is static
algorithm validation, not an original runtime measurement or audible parity.

`engine_bank_packet` ports all26 words with explicit spatial, tunnel and
engine-filter inputs. Main gain channels p4/p5 use the original double Q15
requantization followed by−32767; unity yields−2 and zero yields−32767.
RPM, throttle, pan, Doppler, filter caps and construction-only role fields
retain their native integer domains. The compiled bank controller must turn
this packet into its individual voice commands. Unresolved producer inputs
must remain explicit adapters; they are not replaced by invented curves.

Native Engine initialization `4b3cf0` sets+12c=150 and+134=24000. The normal
Engine update `4bc420` calls `4b3ed0` to change+134 using a bound spatial
control packet, the6.5..50.5 input range, native curve conversion and Q15
table attenuation. Retaining24000 in the centered host listener is an
explicit adapter to that unresolved producer, not a dynamic-spatial port.
The CAR66 compiled graph audit independently proves p17(+12c) unused and
p21(+134 cap) routed only to a retained/unapplied output-device filter.

SFXCTL_Tunnel descriptor8ee758 selects factory4be350, constructor4b5440,
vtable896d74. Constructor instructions4b54ab/4b54b1 initialize+cc/+d0 to0.
These defaults produce p13=-32767,p14=0; dynamic tunnel transitions remain
separate. The graph routes these parameters only to retained/unapplied
device controls, so this declared boundary does not invent gain/pitch rules.

## Separate whine component

ASCII `CAR_WHINE` at897d14 is referenced by descriptor8f0258. Function4ec2f0
registers descriptor91488c and its9-word packet, guarded by global8f86f8
(installed static value1). Its caller4f33b0 additionally requires a byte at
its bound controller+31; otherwise an existing whine instance is stopped.
These conditions must be traced before activating the layer in the host.

The whine packet has p0=0, p1=trunc(owner+64) clamped0..10000,
p2=trunc(spatialGain * owner+64 / cache+4) clamped0..32787 (division only
when cache+4>0), p3=pan clamped0..65536, p4/p5=0, p6=25000,p7=0,p8=32767.
The meanings of owner+64/cache+4 and the controller+31 gate must be closed
before assigning this a physical input. The separate asset inventory locates
CAR_WHINE_00.abk; this function itself does not select a Jaguar/BMW GIN.

Eight native-kernel tests pass after adding bank gain endpoints and full
packet domain/attenuation checks. This pass did not modify vehicle physics,
suspension, transmission, camera, collision guards or world limits.
