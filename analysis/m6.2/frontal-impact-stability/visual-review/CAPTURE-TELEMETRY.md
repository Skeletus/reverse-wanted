# Actual impact-capture telemetry

Derived from retained simulation JSON, not estimated from screenshots.

| Metric | Before | After |
|---|---:|---:|
| Initial speed (km/h) | 180 | 180 |
| Incoming impact speed (km/h) | 180 | 180 |
| First impulse tick | 0 | 0 |
| Maximum yaw deflection (degrees) | 184.567092 | 0.697307652 |
| Final yaw deflection (degrees) | -184.567092 | -0.697307652 |
| Maximum yaw rate (rad/s) | 3.4350061 | 0.16234195 |
| Maximum world X speed (m/s) | 7.785818 | 0.5463426 |
| Boundary ticks | 0 | 0 |
| Maximum penetration (m) | 0.0010001659 | 0 |

before: `analysis\m6.2\frontal-impact-stability\before\gpu-180-verified`; incoming speed uses native integrated velocity immediately before collision.

after: `analysis\m6.2\frontal-impact-stability\after\gpu-180`; incoming speed uses native integrated velocity immediately before collision.

Yaw is unwrapped relative to the initial pre-step heading. A legacy trace lacking that heading at a tick-zero impact leaves deflection unavailable. Contact-point speed includes angular motion and is retained separately from COM translation speed. The road/wall fixture is synthetic; this does not establish original-game parity.
