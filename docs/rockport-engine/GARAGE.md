# Garage, Car Lot and performance

Open the **Garage** tab of the career hub with Q/E or LB/RB. The first
purchase also opens directly from the dealer stage. In the world, a dealer
opens the lot and a shop opens Performance.

| Screen | Controls and behavior |
| --- | --- |
| My Cars | Highlight an owned vehicle to preview it. Open it to switch, release from impound, sell, or work on the active car. The list identifies heat, strikes and fitted packages. |
| Car Lot | Browse all 32 dealer models, including locked cars. Each offer checks the required Blacklist win, garage space and cash. Buying selects the car. |
| Showroom | Use left/right to rotate through eight views of owned cars and dealer cars. The M12 studio renders the vehicle in 3D with its existing lights and reflections. Camera movement blends into the selected inspection or component view. |
| Performance | Select Engine, Transmission, Suspension, Tires, Brakes, Forced Induction or Nitrous. Buy any higher compatible package you have unlocked, or spend a matching Junkman reward marker. |
| Performance tuning | Use left/right to move one step from −5 to +5. Enter or A recenters the selected slider. The mouse can select the on-screen controls. Each change saves to this vehicle. |
| Driving | Hold Left Shift or B under forward throttle after reaching 10 mph. The HUD reads the actual nitrous reservoir. Release and drive at speed to refill. After B ends a phone call, release it and press again to boost. |

Sales require confirmation and return half of the stock price. Installed
parts leave with the vehicle. A held car and the last usable car cannot
be sold. Selling the active car selects the first other usable car.
Purchases, sales, releases and selections use the [career transactions](M11-CAREER.md).
The ten-car purchase limit counts dealer cars. Rival presets and the story
BMW use separate slots, our interpretation of the PC inventory filter.

## Parts and saves

The [vehicle inventory](M11-VEHICLES.md) documents the prices, VLT records,
per-model tier counts and 20 Junkman modifiers. The career data supplies
the Blacklist gates. For example, the three nitrous packages use the
`nos` unlocks for defeating #14, #10 and #5. The shop charges the recovered
list prices. Additional original-game discount rules remain unverified.

Blacklist rewards and the unique-parts challenge supply markers. A marker
adds one permanent modifier per category per car, including when fitted
before a later regular upgrade. Nitrous requires a working package first.
A factory turbocharger or supercharger qualifies for the induction marker.
Each launch builds the car from its original attributes, regular packages,
Junkman modifiers and tuning. See [driving effects and measured comparisons](PERFORMANCE-PHYSICS.md)
for the equations and fixed-step tests.

| Regular package | Adjustable parameters |
| --- | --- |
| Suspension | Steering, handling, ride height and aerodynamics |
| Brakes | Front/rear brake bias |
| Forced induction | Low versus high RPM boost |
| Nitrous | Duration versus power |

Allowing suspension to unlock aerodynamics is a standalone extension so
the slider is available without a cosmetic purchase. Existing saves with
a body kit or spoiler retain their aero access. This work adds no cosmetic
parts or customization screens. The earlier three-position final drive
remains a separate control. Empty Junkman sets and neutral tuning are
omitted from the version 1 save digest to preserve old saves. Existing
keyboard bindings are kept when adding the nitrous control.

## Recovery evidence

The search covered the supplied PC `speed.exe` (SHA-256
`80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`),
its installed attribute carriers, language tables and career records.
The table uses unique ID prefixes from the local [REA evidence bundle](../../target/garage-research/workshop-evidence.json).
These are static findings from this build. The driving measurements below
come from the standalone player.

| Evidence ID | Finding | Basis and confidence |
| --- | --- | --- |
| `ev_3130ccbea916` | Frontend price at +0x4c, nitrous power and duration tradeoff, marker eligibility | High. Ghidra functions 0x581730, 0x66bc10, 0x66bc40 and 0x677fe0. |
| `ev_c019464c3d50` | Relative package stages blend the last two attribute references. Junkman modifiers follow that step. | High. Functions 0x678ad0, 0x678730, 0x678150 and 0x677b20, cross-checked against the installed records. |
| `ev_d28606de3bad`, `ev_a75f2bdcd080` | Vehicle-relative package labels and seven reward descriptors | High. Functions 0x7b63a0 and 0x7a5ee0, language keys and 28-byte descriptors at 0x8f87a0. |
| `ev_92feda4cb9af`, `ev_891865a7b452`, `ev_c019464c3d50` | Seven normalized ranges with ten intervals, fitted-part gates and nitrous refill | High. Slider code at 0x589f10, range pairs at 0x8a9350, gates at 0x593f20 and engine update at 0x692930. |
| `ev_620ef950bad7`, `ev_c019464c3d50` | Half-price sale, ten purchases and last-car protection | High for arithmetic and counts. Medium for mapping the inventory flags to standalone presets. See the call sites below. |

Automatic analysis did not resolve the entire lot handler. Seeding
[0x7c1770 directly in Ghidra](../../target/garage-research/0x7c1770.txt)
identified the calls to the inventory counters at 0x7c1a70 and 0x7c2311.
Both the confirmation at 0x7c234c and the credit path at 0x7c1f5d read
the frontend value and halve it. This recovery does not establish
identical behavior across other PC releases.

## Standalone gameplay check

The [garage tour](../../crates/rockport-game/src/tour/workshop.rs) runs the
Windows player with the standalone feature, packaged data, GPU renderer,
isolated saves and automated inputs. It first verifies a locked offer,
cancellation, starter purchase and last-car protection. It then supplies
a #1 career fixture, a simulated challenge win and $1,000,000 to make all
seven categories testable in the same run.

The tour bought a Golf GTI for $35,000, switched to the Cobalt SS, drove it
stock, bought every highest available regular package and drove it again.
It installed all seven markers, reset and adjusted all seven sliders,
reloaded, drove with boost and launched a career sprint. Selling the GTI
credited $17,500. The reopened profile retained the Cobalt upgrades and
$666,700. Each confirmation also exercised the cancellation path.

| Cobalt SS run | Simulation ticks | Speed | Nitrous left |
| --- | ---: | ---: | ---: |
| Stock free roam | 360 | 53.748 km/h | No bottle |
| Top regular packages, no spray | 360 | 106.457 km/h | 100% |
| Regular packages, Junkman, tuning and spray | 360 | 157.886 km/h | 51.5% |
| Career sprint including countdown | 620 | 79.394 km/h | 69.1% |

The three free-roam samples use three seconds of driving at 120 Hz.
The boosted run presses nitrous after one second. An initial throttle-only
race check sampled a nearly stationary car at tick 840. The sprint
check now captures a moving launch after the countdown with measured
bottle consumption. It covers the start of a race. Full race completion,
a manual campaign and physical controller hardware remain untested here.

Local captures include the [timeline](../../target/workshop-play-final/tour.log),
[telemetry](../../target/workshop-play-final/telemetry.log),
[lot](../../target/workshop-play-final/dealer.png),
[tuning](../../target/workshop-play-final/tuning.png),
[free roam](../../target/workshop-play-final/boost.png),
[sprint](../../target/workshop-play-final/race.png) and
[sale](../../target/workshop-play-final/sell.png). Separate simulation tests
measured changes across 598 regular package steps and 224 individual
Junkman applications. The production player passed `--verify-install`
for all 686 manifest entries. The automated tour is excluded from production.

## Repeat the run

From the checkout, use an existing packed player folder. The example
creates a development executable beside the production player and a new
capture directory for each run. Run it in a fresh PowerShell session.

```powershell
cargo build --locked --offline -p rockport-game --features standalone
$root = (Resolve-Path 'target/garage-player').Path
$env:ROCKPORT_QA_GARAGE = '1'
$env:ROCKPORT_QA_TOUR = "$PWD/target/workshop-$(Get-Date -Format yyyyMMdd-HHmmss)"
Copy-Item target/debug/rockport-game.exe "$root/garage-qa.exe"
$run = Start-Process "$root/garage-qa.exe" -WorkingDirectory $root -WindowStyle Hidden -Wait -PassThru
$run.ExitCode
Get-Content "$env:ROCKPORT_QA_TOUR/telemetry.log"
```
