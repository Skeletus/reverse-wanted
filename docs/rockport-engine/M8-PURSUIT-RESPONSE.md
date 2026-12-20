# Rockport pursuit response

This pass tunes the Rust driver for more aggressive pursuit in free roam
and Pursuit Testing Grounds. The new timing, scoring and maneuvers are
gameplay choices. The earlier [fidelity tests](M8-FIDELITY-PASS.md) remain
useful for checking the underlying steering, pedal and vehicle models.

## Decisions

- A witnessed getaway starts with a confirmed sighting. The driver drops
  the patrol destination and brake history. With an open road ahead, it
  requests the suspect's forward speed plus a closing margin that decreases
  with the gap. The normal drivetrain handles launch and low-speed pursuit.
- [High-speed pursuit](../../crates/rockport-runtime/src/police_driving/catchup.rs)
  adds a throttle-scaled forward force to the police chassis. It starts
  above 110 km/h of player speed and reaches full strength at 165 km/h
  when the gap is large. The driver projects the gap 0.75 seconds ahead,
  tapers the force near the player and removes it within 8 m. Maximum
  extra acceleration at long range is 24–29 m/s² across Heat levels 1–5.
  The ordinary pursuit request is limited to 370 km/h. A trailing unit
  that overtakes the player eases off once it leads by 6 m.
- Pursuit assistance is unavailable to patrols, cold searches, roadblocks, interceptors and
  scripted civilian chases. The driver looks up to 240 m ahead for bends
  and changes of grade. Traffic, formation orders, braking, airborne motion
  and missing road support take precedence. The editor shows the requested
  extra acceleration in Pursuit Testing Grounds while it is active.
- The team keeps a following car behind a moving suspect. A second unit can
  intercept, and a spare can cover another exit. A current witness ahead of
  the player need not take the following car's place.
- [Forecasting](../../crates/rockport-runtime/src/police_prediction.rs) looks
  up to 60 m through short exit connectors. The main driver follows a shared
  near-term destination. Adjacent ramps with a common tangent are resolved
  using travel direction, lateral separation and the preceding observation.
- [Opposing traffic](../../crates/rockport-runtime/src/police_driving/turn.rs)
  can commit one car to a crossing. The driver checks closing time, elevation,
  visibility, walls, road support and moving cars. After the pass it keeps
  steering through the turn, with a reverse leg if space runs out.
- A stopped frontal wall contact can preempt the normal progress timer.
  A short gap to the wall without a contact manifold requires repeated
  obstruction. Backing checks the rear bumper, road support and other cars,
  including the suspect. The driver replans when forward motion is possible.

## High-speed loss of contact

At highway speeds an officer checks sight every 0.1 s. A clear view
straight ahead extends the ordinary sight range by up to 100 m. The
visual check still rejects occlusion, and the extra range does not apply
beside or behind the cruiser.

When all observers lose sight, the team follows the last measured speed,
heading and acceleration along connected roads. A reliable report above
108 km/h can drive a moving search for seven seconds, then the estimated
speed tapers to zero over 1.5 s. Substantial braking shortens the forecast.
The prediction ends at the last reachable point or 850 m, whichever comes
first. The next real observation replaces the estimate. A hidden turn
onto a different exit can still let the player escape.

At least one eligible chaser stays on the likely route, aiming 1.25 s
beyond the current estimate. During this search the limit is 400 km/h
and the additional acceleration is 24–30 m/s² before grip, steering,
traffic and throttle constraints. The hidden player's live pose is excluded
from navigation and long-range yielding. Local collision checks remain
active. The first backup for a lone fast witness has a shorter dispatch
delay and can respond to a recent radio report. Active cars can stay in
the simulation up to 600 m away during a reliable high-speed pursuit.

## High-speed contact and vehicle damage

The team can choose a single aligned cruiser up to 80 m behind the
player when either car reaches 130 km/h. A lone patrol can take this
assignment. The approaching car must already be traveling at least
20 m/s along the player's path. A ground sighting is required in free
roam. The approach ends on loss of sight, an occupied line, a sharp
turn or a pass. An active roadblock ahead takes priority. A real hit
starts a 2.5 s recovery interval for that cruiser.

The assigned driver checks the gap every physics tick and aims at the
rear center with 0.08–0.20 s of lead. On a clear, aligned final approach
within 45 m, the driver uses both cars' headings and turn rates in place
of distant route curvature. It keeps full throttle through contact.
The additional force provides up to 30 m/s² and tapers to zero at
405 km/h. The drivetrain and grade can carry the car beyond that speed.
The collision solver handles momentum transfer and spin.

During a free-roam pursuit, police-initiated impacts add damage according
to the normal impulse divided by player mass. The first 3 m/s of that
velocity change are free. Each further m/s adds four percentage points,
up to 60 per impact. Only the strongest hit per tick counts, followed by
a 0.45 s grace period. The gauge appears after the first damaging hit.
At 100% the pursuit ends as **Wrecked**. The engine stops responding to
throttle and the brakes engage for three seconds while steering remains
available. The car then recovers. Escape, arrest and reset clear damage.

## Reproducing the checks

Set `NFS_MW_ROOT` to the installed game directory and run from the workspace.

```powershell
cargo test --offline -p rockport-runtime --lib
cargo test --offline -p nfsmw-render --lib hud::damage
cargo test --offline -p rockport-runtime --lib -- --ignored --nocapture installed_high_speed_ installed_patrol_encounters installed_ambient_police installed_multilane_splits installed_recovery_responsiveness
cargo test --offline -p rockport-runtime --test police_driving -- --ignored --test-threads=1
```

The [encounter fixture](../../crates/rockport-runtime/src/police_encounters.rs)
starts a patrol sedan at 12 m/s and the player at 34 m/s on lane 10068.
The turn metric records the first time the sedan faces within about 37°
of the escape direction, travels above 5 m/s and applies over half throttle.
The test also checks forward travel at five seconds. The crossing test
checks proximity and player deceleration during the first two seconds.

The high-speed fixture uses the route from lane 10019 to 11893. A Heat 4
COPGTOGHOST starts at 162 km/h, 75 m behind a target moving along the
route at a fixed 212 or 300 km/h. Each comparison resets the same vehicle
and changes only the pursuit assistance. The final run drives both vehicles
through the normal radio, tactics and physics updates with the BMW starting
at 212 km/h and 85% throttle. These checks cover one clear corridor.

Measured with the installed vehicles and collision sectors at 120 Hz

| Target | Duration | Final gap without assist | Final gap with assist | Assisted peak speed |
| --- | --- | --- | --- | --- |
| 212 km/h | 6 s | 38.6 m | 6.3 m | 302.8 km/h |
| 300 km/h | 5 s | 178.5 m | 61.3 m | 368.6 km/h |

In the separate powered run the gap fell from 75 m to 13.8 m after
four seconds. Rear impacts can push the BMW forward. Its speed alone
does not describe the severity of a hit.

The contact fixture runs the BMW at full throttle against a single
cruiser. The Heat 1 car starts 1.25 m to one side. Each row records
the vehicle speeds on the last tick before the collision, the time to
impact and the damage from that single impact.

| Heat | Initial gap | Police at start | BMW at start | Impact time | Police at impact | BMW at impact | Damage |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 35 m | 162 km/h | 212 km/h | 2.07 s | 403.2 km/h | 256.9 km/h | 60% |
| 4 | 42 m | 195 km/h | 212 km/h | 1.88 s | 404.9 km/h | 260.0 km/h | 60% |
| 4 | 38 m | 285 km/h | 300 km/h | 2.25 s | 415.2 km/h | 327.1 km/h | 53% |

Across all three approaches the driver held full throttle with no brake
input on all 167 ticks within 20 m. Additional synthetic impulse samples
exercise the wreck outcome, temporary loss of power and recovery.

The reacquisition fixture disables air support and uses one actual
ground vehicle. At Heat 1 the slower cruiser loses sight as the BMW
pulls away. At Heat 4 the test deliberately withholds observations for
3.5 s after the initial sighting. Both runs check the stored fix during
each blind interval, response delay, physical gap, reacquisition and
collisions. No vehicle is repositioned during the timed runs.

In the Heat 4 run the cruiser started 120 m back. It requested extra
thrust within 0.05 s, reached 327.7 km/h during the missed reports and
closed to 82.7 m after 3.5 s. The next sight sample at 3.6 s located the
BMW. A second loss of sight occurred near the change of grade. At 5 s
the cruiser was still searching at 288.5 km/h and the gap was 66.6 m.

The nine installed split cases check the forecast and routed lane at
144 km/h. They do not simulate driving every exit. The sector 141 recovery
fixture uses a finite barrier and room to reverse. These scenario checks
do not establish a comparative capture rate against the original game.
