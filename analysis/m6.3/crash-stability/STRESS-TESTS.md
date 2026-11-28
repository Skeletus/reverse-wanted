# Stress scenarios and outcomes

All installed sources are read from the original game directory. Diagnostic fixtures and reports are written into the repository. The fixtures preserve original classifications, mass, inertia, collision resources and vehicle-response flags. Fixed poses, speeds, tick counts and authored UUIDs make repeat runs reproducible.

| Scenario | Observed outcome and scope |
| --- | --- |
| Tilted cone, sector 474, 250 km/h | Legacy render exits after the initial image. Corrected fresh captures complete all nine frames. All 360 physics records match the legacy trajectory. |
| Other original placements | Fresh captures pass sectors 171, 744 and 841 at 250 km/h. Sector 841 uses original neighboring ground admitted through streaming. |
| Repeated high-speed original impacts | 30 impacts at each of four selected placements, 120 episodes and 43,200 ticks. Every episode requires contact with the selected registration, finite bodies, unique IDs and valid render transforms. Completed with status zero. |
| Controlled cone/pylon rows | 1, 5, 10, 25, 50 and 100 objects, 250 km/h, 720 ticks. All 12 cases contact every object, including both 100-object rows, with finite state. This isolates coupling in a force-free fixture. |
| Full BMW Testing Grounds rows | 14 scenes, three restoration/driving cycles each, 42 episodes and 40,320 measured ticks. Counts include 1/10/25/50/100 cones and pylons, mixed rows, simultaneous archetypes and destructible barrels. Final acceptance requires floor support and rejects cones/pylons below the authored surface. |
| Simultaneous different archetypes | Four adjacent original prop archetypes. The trace records three distinct archetypes in one tick and up to eight resolved vehicle/prop impacts in the corrected-floor matrix. |
| Destruction/restoration | Water and crash barrels repeat through three cycles. Original storefronts in sectors 757 and 771 receive actual 250 km/h impacts, release six fragments, hide their source and retain static triangle counts. Installed lifecycle tests cover restoration, ownership and cleanup. |
| Streaming activation/deactivation | Four original prop sectors visited five times through full Rockport residency. All 20 admissions complete. Dynamic IDs remain unique. Revisit body counts reflect the existing temporary hidden-state cache. Diagnostic repositioning is identified in the trace. |
| Session lifecycle | Fourteen actual prepared sessions exercise Pause, Step, Resume and Stop. Every Stop releases all ECS identities. Fresh editor checks additionally exercise preparation cancellation, Play, 100 exact neutral Steps and unchanged document bytes. |
| Original tunnel | Sector 749, 30 km/h initial roll, 240 ticks. Travel is 3.66 m, all four wheels retain valid ground, no wall/boundary block, and 19,587 support triangles remain unchanged. The editor completes the tunnel-away-revisit capture separately. |
| Live standalone endurance | 10,800 rendered frames, 45,066 ticks, 375.55 simulated seconds and 2.62 km. Vehicle audio, HUD, camera and full streaming are active. The process exits normally with no dropped profiler records. |
| Final standalone authored scene | 600 real GPU frames, 2,229 ticks, approximately 217 m of driving, actual impacts, two fragments and 76 particles. This runs the saved simultaneous-archetype project through the ordinary project CLI after all corrections. |
| Mixed glass/water rendering | Installed emitters produce five simultaneous texture keys. The legacy executable exits on its three-texture guard. Fresh corrected captures complete. |

## Accepted dense measurements

The post-floor matrix in accepted-2026-11-10 records a 232.2 MiB peak working set. Recorded Drive ticks average 0.699 ms, with p95 2.199 ms, p99 3.557 ms and a maximum of 74.275 ms. This includes setup/settling ticks and original effect handling. Counts peak at 100 bodies, 64 awake bodies, 28 vehicle/prop candidates, eight narrowphase hits/impacts, 156 prop/world contact samples, two fragments and 76 particles. No numerical rejection is recorded.

The maximum tick is retained rather than hidden by a processing cap. The simulation completes its collision work with fixed simulation dt. These measurements do not imply a 120 Hz real-time guarantee for every dense/effect spike.

Full-Drive neutral-coasting runs reach 64 of the 100 arranged props. The controlled coupling fixture reaches all 100. Both results are preserved, so the dense scene count is distinguishable from the actual number of impacted objects.

## Setup failures and invalidated early evidence

The initial sector 841 fixture selected a neighboring single-sector world with no ground. Original neighbor streaming corrects that setup. The initial dense editor/harness decoded whole sectors repeatedly. The harness now preloads four identical fixture meshes, and runtime LayerVisuals separately fixes repeated decoding of resident instances.

Raw review also exposed missing rigid-body floor collision despite early successful exits. In the old data, a cone falls to y=-404.01 m. The corrected surface produces actual contacts and the same example remains at approximately y=0.37065 m after eight seconds. Floor-free runs are excluded from physical acceptance. Investigator-stopped traces and their checksums are retained. ADJUDICATION.json identifies each superseded attempt.

Headless acknowledgement represents CPU preparation only. GPU retirement and original visibility behavior use separate lifecycle tests and real renderer captures. The tests do not claim synchronized original-game parity.
