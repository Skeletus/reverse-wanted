# Original-world results

`matrix-final-side1/aggregate.json` contains **72 completed cases** from the final
physics/effects build: two original storefronts, six launch speeds, three lateral
offsets and matching controls. Speeds are 0.36/60/120/180/220/250 km/h; offsets are
-0.6/0/+0.6 m. Controls remove only storefront runtime registrations while retaining
the same original static world. They are counterfactual host controls, not an
original-game baseline.

| Result | Sector 757 | Sector 771 | Total |
| --- | ---: | ---: | ---: |
| Qualifying original-world impacts |15/15|15/15|30/30|
| One release, six fragments, intact source hidden |15/15|15/15|30/30|
| Low-speed actual contact without release/debris |3/3|3/3|6/6|
| Controls with no source contact or debris |18/18|18/18|36/36|
| Original static triangle count unchanged |36/36|36/36|72/72|

The low-speed fixture starts the real BMW primitive 0.5 mm into the pane after
settling because neutral braking otherwise stops a 0.1 m/s car before the 2 mm gap.
This setup is explicitly recorded as `low_contact_at_start`. Its actual contact
velocity and impulse remain in the trace; nominal launch speed is not substituted
for measured contact velocity. The earlier matrix's no-contact low runs are not
counted as nondestructive-impact evidence.

Maximum yaw rate across the active cases is **0.045939 rad/s in the first ten
ticks**, and **0.123354 rad/s before the first positive static-body contact**.
Do not interpret these original roads as an unobstructed three-second stability
fixture. The longer trajectories encounter curbs, slopes and walls. For example,
sector 757's 250 km/h center run later contacts wall resource 20 around tick 259;
sector 771's high-speed paths can tumble against sloped ground resource 10. Long
trace yaw peaks reach 5.356 rad/s active and 6.856 rad/s in controls. The aggregate
separates the first static-body contact from vertical-wall classification, and
retains every contact's original owner/material/resource information. These
results establish local interaction consistency, not original-game parity or
universal stability after later road collisions.

Sector 771 requires neighboring original ground through full Rockport streaming.
Its own placement sector alone cannot spawn the BMW at the doorway. The harness
loads from the verified 757 ground location, admits the actual neighboring
resources without physics advancement, then places the BMW at the exact 771
approach. Static triangle counts remain 17186 for 757 and 313668 for streamed 771.
No triangle subtraction, synthetic floor or forced destruction event is used.

Thirty matched 757 high-speed/control 360-tick physics traces compare exactly before
and after particle integration (`particle-physics-regression.json`). Timing and
the deliberately revised low-contact setup are excluded from that comparison.

Median per-run mean Drive.step time is 624 µs active versus 153 µs control for 757,
and 587 µs versus 132 µs for 771. Median full load/preload time is 1.416 s and 6.758 s,
respectively. The largest observed single Drive.step is 20.574 ms. These are noisy
wall-clock samples from a development diagnostic build with the existing per-crate optimization settings while other validation
jobs used the machine; load includes the existing world/BMW/resources. They are
not isolated effect benchmarks or a real-time performance guarantee.

Reviewed visual captures are listed in `CAPTURE-NOTES.md`. Capture frames carry
the original particle texture batches and explicit visibility, and use the live
unlit alpha/additive pipeline. Numerical results remain independent of the
offline camera near-plane correction. No synchronized original-game footage or
manual editor driving session is claimed by these automated runs.

