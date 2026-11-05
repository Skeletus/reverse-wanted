# GPU inspection evidence

Both final captures ran the actual Rockport Editor executable with original
installed assets. Each run loaded the selected tunnel, left for another region,
then revisited the same camera pose. The capture harness asserts that the editor
document bytes remain unchanged. Both runs exited successfully with no failed
sectors or streaming diagnostic at any capture. Both inspection PNGs were opened
and visually checked: the inspector is readable, cyan original strip wireframes
align with the roads, and orange original wall boundaries appear in Highlands.

| Capture | Camera | Route | Arrival/revisit raw viewport SHA-256 |
|---|---|---|---|
| [Highlands](gpu-highlands-final/gizmo-collision-inspection.png) | (1713.98,229.13,-4314.65), yaw -1.15 | 749 → 141 → 749 | `c20a4d456249f88027b8333959700aebbd4ad2b9587d60ac320aab263e213f4c` |
| [Highway4](gpu-highway4-final/gizmo-collision-inspection.png) | (151.33,222.22,-2030.25), yaw -0.8 | 1053 → 749 → 1053 | `7a7187356b1b7a16de29417dc6b57f441d46209919d5354444e262851863bc04` |

Arrival/revisit hashes match byte-for-byte for each raw viewport. Full residency,
payload-byte, load/unload and camera rows are in each directory's `coverage.json`.
The initial Highlands run in `gpu-highlands/` retains the earlier first-frame
capture without a visible inspector window. The final capture warms egui's
window layout before capture; no collision behavior changed for that fix.

Reproduction from the repository root (output directories must be new):

```powershell
& ./target/debug/rockport-editor.exe --game-root 'D:/NFS MW/Need for Speed Most Wanted 2005' --collision-inspection --tunnel-capture 'analysis/m6.2/gpu-highlands-final'
& ./target/debug/rockport-editor.exe --game-root 'D:/NFS MW/Need for Speed Most Wanted 2005' --collision-inspection --tunnel-capture 'analysis/m6.2/gpu-highway4-final' --capture-sector 1053 --capture-away-sector 749 --capture-eye 151.33 222.22 -2030.25 --capture-yaw -0.8
```

These are **Edit Mode geometry and streaming captures**, not contact-response,
driving, original-executable parity, or both-direction traversal proof. They do
not certify all unseen surfaces. The displayed inspection-query times (89 faces
in Highlands, 131 in Highway4, both within a 20 m cube) are illustrative debug
snapshot timings, not a physics performance benchmark.
