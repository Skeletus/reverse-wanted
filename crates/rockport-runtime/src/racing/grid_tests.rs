//! Headless grid checks against the owner's installed collision and vehicle data.
use super::{catalog, driver, read, Course};
use glam::Vec3;
use nfsmw_vehicle::{forward, right, CollisionWorld, Config, Vehicle};
use rockport_assets::{sector::SectorLoader, vehicles::Source};
use rockport_world::navigation::Network;
use std::{collections::HashMap, error::Error, path::PathBuf, sync::Arc};

/// Audit the difference between authored marker centers and the controls on
/// the selected route. The grid here is a route anchor, before slot offsets.
#[test]
#[ignore = "requires NFS_MW_ROOT and the original full Rockport installation"]
fn installed_marker_offsets() -> Result<(), Box<dyn Error>> {
    use super::course::point;
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let graph = Network::load_installed(&root)?;
    let mut counts = [0_usize; 4];
    for src in read(&root)? {
        let course = Course::build(&root, src, &graph)?;
        let route = &course.route;
        let src = &course.src;
        let mut record = |kind: usize, index: usize, raw: Vec3, mapped: Vec3| {
            let delta = mapped - raw;
            let horizontal = delta.with_y(0.).length();
            let name = ["start", "checkpoint", "finish", "camera"][kind];
            assert!(delta.is_finite(), "{} {name} {index}", src.name);
            counts[kind] += 1;
            println!(
                "MARKER {} {name} {index} {:.3} {horizontal:.3} {:.3} {raw:.3?} {mapped:.3?}",
                src.name,
                delta.length(),
                delta.y
            );
            // The only finish without a nearby road belongs to a developer
            // test. Catch wrong-branch regressions elsewhere.
            if !(kind == 2 && src.name == "race_bin_opm/20_2_2_habib_test") {
                assert!(
                    horizontal <= 25.,
                    "{} {name} {index} is {horizontal:.2} m from its authored center",
                    src.name
                );
            }
        };
        record(0, 1, point(&src.start), route.sample(course.grid_distance));
        assert_eq!(course.gates.len(), src.checkpoints.len() + 1);
        for (i, gate) in src.checkpoints.iter().enumerate() {
            record(1, i + 1, point(gate), course.gates[i].point);
        }
        record(2, 1, point(&src.finish), course.gates.last().unwrap().point);
        // Course sorts the controls by along-route distance. Retain the array
        // index of each camera so diagnostics identify its original record.
        let mut cameras = src
            .speedtraps
            .iter()
            .enumerate()
            .map(|(i, g)| {
                let raw = point(g);
                (route.closest(raw, 0., route.length()), i + 1, raw)
            })
            .collect::<Vec<_>>();
        cameras.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert_eq!(course.cameras.len(), cameras.len());
        for ((distance, i, raw), control) in cameras.into_iter().zip(course.cameras) {
            assert_eq!(distance, control.distance);
            record(3, i, raw, control.point);
        }
    }
    assert_eq!(counts, [217, 1990, 217, 197]);
    Ok(())
}

// Mirror drive::bmw_model and load_world_with_unit without loading the render mesh.
fn player_config(attributes: &[u8]) -> Result<Config, Box<dyn Error>> {
    let wheels = rockport_assets::attributes::wheels(attributes, "BMWM3GTRE46")?.vectors;
    let midpoint = (wheels[0][0] + wheels[2][0]) * 0.5;
    Ok(Config {
        wheel_offsets: [0, 1, 3, 2]
            .map(|i| Vec3::new(-wheels[i][1] * 1.08, 0., midpoint - wheels[i][0])),
        wheel_radius: wheels[0][3],
    })
}

#[test]
#[ignore = "requires NFS_MW_ROOT and the original full Rockport installation"]
fn installed_starting_grids() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let graph = Network::load_installed(&root)?;
    let attributes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?;
    let player = player_config(&attributes)?;
    let mut handling = crate::native_handling::read(&root, &attributes, 0)?
        .0
        .into_config();
    handling.ai_steering = true;
    let source = Source::open(&root)?;
    let index = source.attributes()?;
    let events = catalog(&root)?;
    assert_eq!(events.len(), 217);
    let mut units = HashMap::new();
    let mut loader = SectorLoader::new(&root)?;
    let inventory = loader.streaming_inventory()?;
    let mut worlds = HashMap::new();
    let mut failures = Vec::new();
    let mut slots = 0;
    let mut xz_shifts = 0;
    let mut large_height_changes = 0;
    let mut max_delta = 0_f32;
    for src in read(&root)? {
        let event = events.iter().find(|e| e.id == src.name).unwrap();
        let course = match Course::build(&root, src, &graph) {
            Ok(course) => course,
            Err(e) => {
                failures.push(format!("{} course build failed: {e}", event.id));
                continue;
            }
        };
        // Drive admits the nearest AABB first, then the remaining sectors within
        // 45 m in inventory order. Camera geometry doesn't supply wheel support.
        let origin = course.grid(0).0;
        let distance = |s: &rockport_assets::sector::SectorInfo| {
            origin.distance_squared(origin.clamp(s.bounds_min.into(), s.bounds_max.into()))
        };
        let first = inventory
            .iter()
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
            .unwrap();
        let mut sectors = Vec::new();
        for s in std::iter::once(first).chain(
            inventory
                .iter()
                .filter(|s| s.id != first.id && distance(s) <= 45. * 45.),
        ) {
            let entry = match worlds.entry(s.id) {
                std::collections::hash_map::Entry::Occupied(cached) => cached.into_mut(),
                std::collections::hash_map::Entry::Vacant(vacant) => {
                    let geometry = loader.collision_geometry(s.id)?;
                    let empty = geometry.triangles.is_empty() && geometry.walls.is_empty();
                    let world =
                        crate::ground_world::build(geometry, s, &attributes, vec![], vec![])?;
                    vacant.insert((empty, Arc::new(world)))
                }
            };
            if s.id == first.id || !entry.0 {
                sectors.push(Arc::clone(&entry.1));
            }
        }
        let world = CollisionWorld::from_sectors(sectors)?;
        let cars = event.cars();
        for (slot, id) in std::iter::once("BMWM3GTRE46")
            .chain(cars.iter().map(String::as_str))
            .enumerate()
        {
            slots += 1;
            let raw = course.grid(slot).0;
            let (grid, yaw) = course.supported_grid(slot, &world);
            let unit = if slot == 0 {
                None
            } else {
                if !units.contains_key(id) {
                    units.insert(id.to_owned(), driver::installed(&source, &index, id)?.0);
                }
                Some(units[id])
            };
            let spawn = |point| match unit {
                Some(unit) => unit.vehicle(&world, (point, yaw), handling.clone()),
                None => Vehicle::spawn_with_config(&world, point, yaw, player),
            };
            let offset = grid - super::course::point(&course.src.start);
            let label = format!(
                "{} slot={} {id} sector={} at={grid:.2?} yaw={:.1} along={:.2} right={:.2}",
                event.id,
                slot + 1,
                first.id,
                yaw.to_degrees(),
                offset.dot(forward(yaw)),
                offset.dot(right(yaw))
            );
            match spawn(grid) {
                Ok(vehicle) => {
                    let displacement = vehicle.state.position - raw;
                    let dy = displacement.y;
                    let shifted = displacement.with_y(0.).length() > 0.01;
                    xz_shifts += usize::from(shifted);
                    large_height_changes += usize::from(dy.abs() > 2.);
                    max_delta = max_delta.max(dy.abs());
                    if dy.abs() > 2. || shifted {
                        println!("GRID adjustment {label} from={raw:.2?} displacement={displacement:.2?}");
                    }
                }
                Err(error) => {
                    // Probe nearby locations only for diagnostics. A supported
                    // neighbor never changes the result for the actual grid.
                    let mut nearby = None;
                    'search: for step in 1..=16 {
                        let d = step as f32 * 0.5;
                        for (along, side, up) in [
                            (0., d, 0.),
                            (0., -d, 0.),
                            (d, 0., 0.),
                            (-d, 0., 0.),
                            (0., 0., d),
                        ] {
                            let p = grid + forward(yaw) * along + right(yaw) * side + Vec3::Y * up;
                            if let Ok(vehicle) = spawn(p) {
                                nearby = Some((along, side, up, vehicle.state.position.y - grid.y));
                                break 'search;
                            }
                        }
                    }
                    let ground = world.ground_height(grid, 2., 30.).map(|y| y - grid.y);
                    failures.push(format!("{label} {error} ground_dy={ground:.2?} supported(along,right,up,dy)={nearby:.2?}"));
                }
            }
        }
    }
    println!(
        "GRID {} events, {slots} grid slots, {} sectors, {} rival models, {xz_shifts} lateral or longitudinal adjustments, {large_height_changes} height changes over 2 m, max |dy|={max_delta:.2} m, {} failures",
        events.len(), worlds.len(), units.len(), failures.len()
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert_eq!(
        slots,
        events
            .iter()
            .map(|e| 1 + usize::from(e.opponents))
            .sum::<usize>()
    );
    Ok(())
}
