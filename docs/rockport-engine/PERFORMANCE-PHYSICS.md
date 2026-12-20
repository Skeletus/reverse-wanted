# Performance parts on the road

The standalone player reads each ride's ordinary packages, Junkman parts and
tuning from its career launch document. The vehicle builder resolves ordinary
VLT rows, applies each Junkman multiplier once and then builds the drivetrain
and both axles. Roam and race use the same player assembly. Opponents have
independent configurations. Reloading a ride starts from its original records.

The local PC executable has SHA-256
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`.
The [M11 vehicle inventory](M11-VEHICLES.md) identifies the same attribute
carriers. The following references point to retained Ghidra exports. The
slider setup at `0x589f10` divides the range into ten intervals. The eleven
signed positions map to −1 through +1.
In this table `s` is that normalized value.

| Tuning packet | Consumer | Effect |
| --- | --- | --- |
| Steering +0x00 | [0x68e9e0](../../analysis/m5/ghidra-steering-typed/0x68e9e0.txt) | Multiply target steering lock by `1 + 0.2s` before the steering history and rate limit. |
| Handling +0x04 | [0x6a9b40](../../analysis/m5/ghidra-controls-typed/0x6a9b40.txt) | Multiply lateral grip by `1 + 0.2s` and longitudinal grip by `1 − 0.2s`. |
| Brakes +0x08 | [0x6a9b40](../../analysis/m5/ghidra-controls-typed/0x6a9b40.txt) | Front and rear brake inputs use factors `1 + 0.5s` and `1 − 0.5s`. |
| Ride height +0x0c | [0x6b1dd0](../../analysis/m5/ghidra-components/0x6b1dd0.txt), [0x68d800](../../analysis/m5/ghidra-body-com-update/0x68d800.txt), [0x6aa020](../../analysis/m5/ghidra-wheel-corrected/0x6aa020.txt) | Add `s` inches to the suspension geometry and the ride term used for the center of mass. The preview moves the shell and holds the wheels on the floor. |
| Aerodynamics +0x10 | [0x68d8e0](../../analysis/m5/ghidra-aero-force/0x68d8e0.txt) | Drag and downforce both scale by `1 + 0.25s`. |
| Nitrous +0x14 | [0x692930](../../analysis/m5/ghidra-powertrain-virtual/0x692930.txt), 0x66bc10, 0x66bc40 | The torque gain scales by `1 + 0.25s` and the full bottle duration by `1 − 0.25s`. |
| Induction +0x18 | [0x66bc60](../../analysis/m5/ghidra-crank-induction-threshold/0x66bc60.txt), [0x66bcc0](../../analysis/m5/ghidra-crank-peak/0x66bcc0.txt) | Scale low and high boost by `1 − 0.25s` and `1 + 0.25s`. An existing spool threshold moves up to a quarter of the way toward idle or redline. |

## Nitrous

[EngineRacer](../../analysis/m5/ghidra-powertrain/0x6af740.txt) updates
the bottle before shifting. Its [torque getter](../../analysis/m5/ghidra-powertrain-virtual/0x691d40.txt)
multiplies induction-adjusted torque before the clutch and differential.
Tire slip, braking, gearing and the limiter still constrain the car.

The installed executable's engine interface at `0x8ab6e0` uses `0x6a0430`
to test positive duration and gain, and `0x6a0410` to check the active
meter at engine +0x100. The 10 mph start and 5 mph continuation gates
come from `0x8aac84` and `0x8aac18`. The mph scalar at `0x8967e0` is
2.23699 and the tuning scalar at `0x8910f0` is 0.25.

Hold nitrous with positive throttle in a forward gear. The fitted bottle
starts full when a session starts. Releasing the button starts a two-second
recharge delay. The installed profiles specify 50 seconds per full bottle
at 50 mph, falling to 30 seconds at 100 mph. Lower speeds inhibit recharge.
The HUD arc reads the same reservoir as the torque calculation.

The standalone adapter uses forward velocity from the body solver. It covers
ordinary player driving. Special unlimited-boost modes and external event
bonuses in the original engine are outside this implementation.

## Reproduction

Set `NFS_MW_ROOT` to the installed PC game and run from the checkout.

```powershell
cargo test --offline --locked -p nfsmw-vehicle --lib performance::
cargo test --offline --locked -p nfsmw-render --lib nitrous
cargo test --offline --locked -p rockport-runtime --lib garage:: -- --include-ignored --test-threads=1 --nocapture
```

The [driving comparison](../../crates/rockport-runtime/src/garage/performance_tests.rs)
starts each car at rest on a flat collision surface. With the same 120 Hz
pedal input it accelerates for seven seconds, requests nitrous from 3 to
4.5 seconds, turns for one second and brakes in the corner for one second.
It compares consecutive packages within each category, each Junkman part on
top of the highest packages, and the GTI's tuning extremes. These are
standalone simulation measurements. A gearing or boost change can reduce
speed at one sampling point by changing shift timing or spool response.

The installed run found a measurable difference for all 598 regular package
steps and 224 individual Junkman applications across 32 dealer models.
All 32 also completed the run with all seven Junkman parts combined. The
separate compatibility sweep passed 183 vehicle configurations.

| Vehicle | Stock at 7 s | All regular upgrades | All regular upgrades with nitrous |
| --- | ---: | ---: | ---: |
| Cobalt SS | 114.52 km/h | 205.45 km/h | 225.59 km/h |
| Golf GTI | 120.21 km/h | 204.50 km/h | 225.01 km/h |
| Carrera GT | 185.61 km/h | 219.13 km/h | 241.71 km/h |

On the GTI, moving the nitrous slider from −5 to +5 raised the 7-second
speed from 221.14 to 228.34 km/h and left 68.3% instead of 84.3% in the
tank at 9 seconds. The ride-height extremes changed the body reference
height by 50.8 mm. The brake packages in isolation reduced speed after
the braking segment from 86.77 km/h stock to 82.42 km/h with Ultimate brakes.
