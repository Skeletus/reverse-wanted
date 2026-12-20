# M8 Police Vehicle Physics

## Shared solver and police inputs

Player-driven and AI-driven police both use the BMW's `Vehicle::native_substep` and `NativeForcePath`. Steering input takes a different owner path for AI. Spring, bump and rebound damping, anti-roll, tire forces, gravity, angular integration, and static contact all use the same vehicle kernels. Walls use a swept compound shape. Terrain uses a separate point manifold. Pair contacts use a separate host pass.

The installed police adapter supplied four underside points as chassis terrain probes. After inversion they were above the body, so the solver could only arrest the fall after the roof and much of the vehicle had crossed the road. The adapter also used two generic wall boxes, uniform box inertia, a fixed front bias, symmetric axle dimensions, preview wheel radii, and authored substitutes for several tire and chassis inputs.

The installed adapter now reads the unit's own collision children and point list, racer inertia scales, tire and brake records, axle geometry, ride height, travel, weight bias and aerodynamic coefficients. It keeps using the shared suspension and collision solver. In the reconstruction, some rendered roofs and portions of the upper body extend beyond the original terrain point list. The police adapter adds a small set of real upper-body support points from the stock body mesh. These points use the same terrain response and exclude wheels and equipment. This is a host contact approximation. The independently decoded wall shape is kept for walls and pair contacts.

## Executable evidence

The target PE is SHA-256 `80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c`. REA `batch_decompile` resolved `0x6ba510`, `0x66a730`, `0x66a890`, `0x6e8f50` and `0x6978f0` in record `ev_6b2f2fca177594d098e85274942b644664d3a7daac58671f5b20089265d0a4e1`. The exported bundle is `target/police-followup/physics-rea.json`. The independent Ghidra headless exports with assembly and direct references are in `target/police-followup/physics/`, with invocation logs in `physics-ghidra.log` and `physics-suspension-ghidra.log` beside that directory.

| Address | Static finding |
| --- | --- |
| `0x66a730`, `0x66a890` | Collision-model construction selects and registers the extra point list separately from child primitives. |
| `0x6a6da0`, `0x6ba510` | Raw child flags map independently to runtime wall and terrain participation. The terrain pass traverses selected box corners and registered point lists, queries the surface at transformed points, then passes a bounded contact list to `0x697ce0`. |
| `0x6e8f50` | Racer construction derives local diagonal inertia from the model extents, mass and per-axis layout scales. |
| `0x68d800`, `0x6aa020` | Suspension uses axle position and chassis weight bias for the live COM. The wheel update reads per-axle travel, spring, damping, and anti-roll inputs. |
| `0x6978f0` | Rigid-body integration consumes the accumulated body force and torque and updates pose and angular state. |

The installed asset test decodes 16 terrain points for each of the nine variants. Original-game wheel loads and impact responses have yet to be matched against synchronized runtime data. Dynamic pair contact coefficients and the host static solver's restitution and friction remain separate parity questions.

## Reproduction

Set `NFS_MW_ROOT` to the installed original game directory and run from the repository root.

```powershell
cargo test -p rockport-runtime --lib installed_chassis -- --ignored --nocapture
cargo test -p rockport-runtime --lib installed_models_spawn_drive_and_hit_barrier -- --ignored --nocapture
cargo test -p rockport-runtime --lib installed_police_ -- --ignored --nocapture
cargo test -p rockport-runtime --test police_driving -- --ignored --nocapture
cargo test -p rockport-runtime --lib original_playable_force_motion_and_reset -- --ignored
```

The inverted drop uses a two-metre release and a physical floor in the chassis collision index. It measures the visible body and wall volume separately using the same car and solver. The legacy setup reached 1.932 m of visible penetration. The final fixture measured approximately 1 mm at its deepest visible point. The driving fixture covers a standing launch, a banked turn at 30 m/s, braking, a raised ramp lip, takeoff and landing for all nine installed variants. The city and test grounds tests exercise the production autonomous controller through the playable physics and streamed world with scripted inputs.
