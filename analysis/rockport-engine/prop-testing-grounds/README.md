# Prop Testing Grounds

## Launch

Run this in PowerShell from the repository root.

```powershell
$env:NFS_MW_ROOT = 'D:\NFS MW\Need for Speed Most Wanted 2005'
cargo run -p rockport-editor
```

Click **Prop Testing Grounds** in the editor toolbar. The first switch generates and saves the project at `.rockport/prop-testing-grounds/project.rockport.json`. Use **Save All** on the active scene to persist edits. **Rockport** restores the previous Rockport document, Undo/Redo history, and free camera. Switching during Play ends the active run.

The saved project also opens directly in the editor or standalone runtime.

```powershell
cargo run -p rockport-editor -- --project .rockport/prop-testing-grounds
cargo run -p nfsmw-drive -- --project .rockport/prop-testing-grounds
cargo run -p nfsmw-drive -- --project .rockport/prop-testing-grounds --validate-project
```

## Scene architecture

The persisted `world_profile` selects a scene through `SceneKind`. Existing projects keep the `nfsmw-pc-l2ra` profile. The Testing Grounds profile shares project validation, BMW construction, authored prop admission, runtime ECS, renderer, and project storage. Its world loader builds ground from two engine-authored triangles and skips Rockport collision construction, native prop admission, and world streaming.

A scene switch replaces the renderer scene and clears sector uploads, authored visual residency, particles, and HUD resources. The editor drops its previous streaming or gameplay session and retains the previous scene's document, project store, and editing camera. Play still builds a fresh runtime from the current document. Stop releases that runtime and restores the scene's edit presentation.

## Layout and workflow

The 1,600 m square surface uses the existing synthetic ground material defaults. The marked lane runs along negative Z with the BMW at `(0, 0, 650)`. The default gallery starts east of the lane and groups entries by visual category, movable behavior, and breakable behavior. The catalog drives gallery generation. The installed sample contained 33 visual placements, two movable archetypes, and one breakable archetype. See [installed catalog](installed-catalog.csv).

1. In Edit mode, use right-drag and WASD to fly. Select a gallery object from the hierarchy or click its nearby viewport label. Use the regular transform tools, Duplicate, and Delete. **Reset selected object** restores its initial transform. **Reset scene (undoable)** restores the generated layout.
2. Open **Prop catalog and impact lane**. Search by name or ID, or filter by unmapped functionality. Choose a catalog entry, set the distance in metres, and click **Set impact target**. Target distance is measured from the active spawn along its heading.
3. Click **Play**, focus the viewport, and use W/S to accelerate and brake, A/D to steer, and E/Q to shift up and down. Use longer distances for higher speeds and brake to adjust the approach speed. A visual-only target will register no solver contact.
4. Open **Impact results** during Play or Pause and click **Record current run**. **Reset BMW and target** starts a fresh run from the saved editor pose and target. **Export JSON** writes the recorded snapshots to the active project directory.

## Evidence and classification

The catalog reads installed scenery from sectors 141, 171, 1848, and 757 using the existing `L2RA.BUN` and `STREAML2RA.BUN` loader. Visual placement IDs carry the section, scene, and placement ordinal. Visual groups inferred from names are for browsing only. The visual path preserves source placement orientation and scale when rebasing the mesh around its bounds.

| Source | Testing Grounds classification | Boundary |
| --- | --- | --- |
| Registered original cones and pylons | Movable, provisional host response | Exact registered visuals, original mass and inertia, existing M6.3 contact policy |
| Campus storefront `XO_Campus_BreakDoor01_1`, section 757 | Breakable, provisional host response | Existing M6.3C sequence, six original fragments, glass SFX and `glasstrail1` where available |
| Decoded scenery such as signs, foliage, fences, poles and street furniture | Visual only, original physics unknown | No collider or effect bindings assigned by appearance |
| Other glass, wooden and chain-link fences, metal posts, crates, and scripted Pursuit Breakers | Unsupported behavior | Existing native registration evidence identifies candidates. Each requires its own collider and behavior validation. |

The [original destructible inventory](../../m6.3/destruction-effects/DESTRUCTIBLE-INVENTORY.md) records the registration and resource evidence used by the existing loaders. No additional behavior was assigned from name matches.

## Inspection and telemetry limits

- The catalog shows source IDs, reconstructed collision properties, policy, and known effect mappings. The existing runtime collision inspector supplies live prop poses, velocities, destruction stages, and fragment diagnostics. Unknown material mappings remain unassigned.
- The run snapshot records first-contact approach speed, summed solver impulses, current target displacement and rotation where an intact body remains, destruction activation, peak debris count, accepted audio requests, particle emission observed by the host, and target diagnostics. Audio-device playback itself is unmeasured and exports as null.
- The catalog is a bounded sample. It does not enumerate undecodable formats, every original placement, or every missing dependency. The visual filters group unmapped effects based on available bindings.
- The edit-mode BMW preview marks the generated start. Play and target placement use the current document spawn. The lane is sized for high-speed runs. Its full 20–250 km/h envelope still requires manual testing.
- Original-game parity remains unmeasured.
