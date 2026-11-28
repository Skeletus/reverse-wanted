# Changes

Added a Windows process watcher and opt-in runtime physics traces. Expanded the existing controlled prop fixture with fixed 250 km/h rows and finite-state checks. Candidate counters observe the existing collision path without changing pair selection or resolution.

Source-placement inverses for original props and fragments now use `Affine3A`. This preserves the exact affine row required by both renderer update paths. The unit test `tilted_original_cone_keeps_exact_affine_render_contract_after_impact` uses the failing installed sector 474 matrix and checks the published transform and its world-space mapping.

The renderer now admits up to five particle texture batches per frame and five resident texture entries. That covers the installed glass and water texture sets and their shared smoke texture in one renderer. The vertex and index budgets, material validation and texture identity checks remain in force.

`LayerVisuals` retains each resident instance's draw ID and payload-byte count. It decodes a visual on admission or document revision, charges cached instances to the existing budget, and unloads evicted instances. A regression verifies source independence after admission and invalidation on revision.

The authored Testing Grounds surface now supplies the same two triangles to wheel support and rigid-body static collision. The installed cone test requires a real landing contact, and the dense fixture checks that cones and pylons remain above the floor. This corrects the missing test-world collision representation using the existing solver.

The standalone profiling input `NFS_MW_PROFILE_INPUT=stress` repeats the existing 1,560-tick diagnostic control sequence. `NFS_MW_PROFILE_FRAMES` bounds the run. These settings enable reproducible endurance measurements through the actual desktop loop.

`tools/run_m63_crash_stress.ps1` runs original-placement GPU captures, repeated full-Drive impacts, isolated Testing Grounds rows and mixed props, streaming churn, original storefront destruction, editor smoke scenarios and standalone measurements. `tools/m63_summarize_stability.py` derives distributions and high-water counts from the retained traces. The authored stress props receive fixed UUIDs so draw identities and effect seeds are reproducible.
