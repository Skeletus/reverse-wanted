# M5 manual driving comparison

Start the Rust build with:

```powershell
cargo run -p nfsmw-drive --offline -- --game-root "D:\NFS MW\Need for Speed Most Wanted 2005" --rosewood
```

The current M4 Rosewood limits remain enforced. W accelerates, S brakes then
reverses, A/D steer, Space applies the handbrake, R resets and F12 captures.
Use the same BMW race variant and upgrade/tuning configuration in the original.
Avoid traffic, collisions, nitrous, speedbreaker and sloping roads for initial
comparisons. Let the suspension settle before starting.

1. Stationary full-throttle launch: compare time to 60 and 100 km/h, wheelspin,
   RPM rise and each gear change. Separately try a partial-throttle start.
2. Braking from 100 km/h: release throttle and apply full service brake; compare
   distance to rest and wheel/body behavior. Test brake release and restart.
3. Low-speed constant steering: compare turning radius, inside/outside wheel
   angles and forward/reverse behavior.
4. Straight running at 60 km/h: hold a short steering input, then release;
   compare yaw buildup, lateral momentum and recovery.
5. Sustained corner: compare speed loss, outward slip, body roll and response to
   throttle lift, service brake and handbrake separately.

Record the game configuration, road/initial heading, initial speed, input timing
and frame timing for each result. Speedometer observations are useful feedback
but are not yet a matched numerical trace. The CLI `--handling-scenarios DIR`
records Rust flat-course scenarios with velocity, angular velocity and wheel
loads; `tools/compare_handling.py --reference-original FILE` accepts an original
trace in the documented common CSV frame. Unmatched subjective observations
should be recorded separately from verified executable algorithms.

## User observations, 2026-10-14

Subjective original/playable comparison supplied by the user: suspension feels
close and should be preserved; original standing starts show more noticeable
wheelspin; steering is too sensitive and remains too effective at high speed;
intermittent 1–2 second freezes prevent reliable evaluation. These observations
are valuable direction, not matched numerical measurements. Performance is
investigated before launch and steering changes. See performance-investigation.md.

Confirmed comparison baseline (2026-10-14): keyboard, no handling tuning changes. Suspension subjectively close; preserve it pending contrary evidence.


## Automatic transmission and rest comparisons

Use keyboard and stock tuning as confirmed. Capture both the HUD and actual movement against fixed road markings. On each run use the same BMW variant, upgrades, road direction and settling interval. Do not treat a displayed zero as exact zero velocity.

- Brake from 5 km/h and keep S held, then repeat releasing S after stopping. Sustained S may select reverse; distinguish full service-brake hold from the keyboard brake/reverse mapping.
- Release both pedals in first gear on flat ground; record displacement over 20 seconds. Repeat on the same mild uphill/downhill sections, with and without handbrake.
- Compare partial and full throttle launches. Record RPM/time at each gear change and wheelspin separately from later shift peaks.
- Accelerate through each automatic gear, release throttle, and compare downshift order, RPM, delay and re-engagement; repeat with moderate throttle.
- Reverse slowly and press W to change direction; repeat forward-to-reverse with S. Note actual speed when direction changes and pedal release behavior.

Rust diagnostic replay: --low-speed-scenarios OUTPUT_DIR. The generated profile.txt declares synthetic course slopes, the 120 Hz fixed tick and which scenarios bypass player input. These traces are not original-game measurements. --capture-dir OUTPUT_DIR records full native snapshots during playable manual driving, including unrounded HUD speed, wheel/contact state, forces and shift state. F12 also saves a snapshot.


## HUD and body roll comparison

Confirmed units: km/h. Match the original game's resolution/aspect ratio, camera distance, HUD style and stock BMWM3GTRE46 variant. Compare speed digits (original truncation, not rounded title speed), RPM needle, redline/dial range, gear glyphs during shifts and reversals, alpha and authored placement. Current original Custom00 artwork is selected; the original profile's HUD-type/skin selection remains unverified. NOS reservoir and radial effects are not active.

For roll, record matched left/right steering pulses at actual low/medium/high speeds, both coasting and with W held. Release steering and compare rebound/recovery. Original no-pedal idle brake makes the low-speed coasting case a braking transient. Match camera viewpoint before judging roll amplitude; the reconstructed camera remains a visual fit. Current physical roll is small but reaches the renderer without being flattened.

Reproduce the CSV measurements with --roll-scenarios DIR and the GPU fixture with --roll-gpu-captures DIR. The latter uses original car/HUD assets on a clearly identified synthetic checker floor, not expanded Rockport. It steps actual native dynamics and injects no roll angles, poses or velocity. Normal --rosewood gameplay retains existing geographical limits.


## Original manual-mode video reference, 2026-10-17

See [video findings](gameplay-video/README.md). User confirms manual transmission throughout, Q downshift/E upshift. Displayed gear transitions are retained in gameplay-video/observations.json without button timestamps. Compare them against manual mode, not Rust automatic decisions. Recorded dial markings extend to 10000 and the localized label is km/h; audit upstream range/profile/localization before claiming the current 9000 dial and English label match this session.
