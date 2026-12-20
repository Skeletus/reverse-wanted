//! Installed start-marker coverage, without constructing render scenes or AI.
use glam::Vec3;
use nfsmw_formats::event_barriers::career::catalog;
use nfsmw_vehicle::{CollisionWorld, Config, Vehicle};
use rockport_assets::{
    sector::{SectorInfo, SectorLoader},
    vehicles,
};
use rockport_runtime::{
    career::point,
    project::{career_spawn, career_start_disks},
};
use std::{
    collections::{hash_map::Entry, BTreeSet, HashMap},
    error::Error,
    path::PathBuf,
    sync::Arc,
};

#[test]
#[ignore = "requires the original NFS_MW_ROOT installation"]
fn installed_career_starts() -> Result<(), Box<dyn Error>> {
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let source = vehicles::Source::open(&root)?;
    let data = catalog(
        &std::fs::read(root.join("GLOBAL/gameplay.bin"))?,
        source.global_carrier(),
    )?;
    let attributes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?;
    let index = source.attributes()?;
    let bmw = vehicles::RACE_BMW.name;
    let mut garage = BTreeSet::from([bmw.to_owned()]);
    garage.extend(
        rockport_assets::garage::catalog(&root)?
            .into_iter()
            .map(|c| c.model),
    );
    garage.extend(data.ranks.iter().map(|r| r.model.clone()));
    let mut configs = HashMap::new();
    for id in garage.iter().chain(
        data.challenges
            .iter()
            .filter(|c| c.event.is_none())
            .map(|c| &c.model),
    ) {
        if configs.contains_key(id) {
            continue;
        }
        // Match the two player constructors in drive and pursuit_grounds.
        let config = if id == bmw {
            let w = rockport_assets::attributes::wheels(&attributes, bmw)?.vectors;
            let midpoint = (w[0][0] + w[2][0]) * 0.5;
            Config {
                wheel_offsets: [0, 1, 3, 2]
                    .map(|i| Vec3::new(-w[i][1] * 1.08, 0., midpoint - w[i][0])),
                wheel_radius: w[0][3],
            }
        } else {
            let def = vehicles::RACERS
                .iter()
                .chain(vehicles::POLICE.iter())
                .chain(
                    vehicles::CIVILIAN
                        .iter()
                        .filter(|c| c.name.starts_with("CS_")),
                )
                .find(|c| c.name == id || c.model_name == id)
                .ok_or_else(|| format!("Missing vehicle {id}"))?;
            let profile = vehicles::profile(&index, *def)?;
            let axles = profile.axle_tuning().ok_or("Missing axle tuning")?;
            let (x, z) = (axles.track_m[0] * 0.5, axles.wheelbase_m * 0.5);
            Config {
                wheel_offsets: [(-x, -z), (x, -z), (-x, z), (x, z)]
                    .map(|(x, z)| Vec3::new(x, 0., z)),
                wheel_radius: profile.wheels[0][3],
            }
        };
        configs.insert(id.clone(), config);
    }
    let mut markers = Vec::new();
    for obj in data.ranks.iter().flat_map(|r| &r.objectives) {
        markers.push((obj.id.clone(), obj.start, None));
    }
    for site in &data.sites {
        markers.push((site.id.clone(), site.spawn, None));
    }
    for c in data.challenges.iter().filter(|c| c.event.is_none()) {
        markers.push((
            format!("challenge {}", c.number),
            c.start,
            Some(c.model.as_str()),
        ));
    }
    markers.push((data.finale.id.clone(), data.finale.start, Some(bmw)));
    let mut loader = SectorLoader::new(&root)?;
    let inventory = loader.streaming_inventory()?;
    let owners = loader.scene_owners()?;
    let visibility = nfsmw_formats::world_visibility::WorldVisibility::parse(&std::fs::read(
        root.join("TRACKS/L2RA.BUN"),
    )?)?;
    let mut worlds = HashMap::new();
    let mut failures = Vec::new();
    let (mut tested, mut max_drop) = (0, 0_f32);
    for (id, marker, fixed) in &markers {
        let origin = point(*marker);
        let yaw = marker.heading_deg.to_radians() - std::f32::consts::FRAC_PI_2;
        // The player world admits the closest sector first, then neighbors
        // within 45 m and the owners of the current road regions.
        let roads = career_start_disks(origin, &visibility, &owners);
        let distance = |s: &SectorInfo| {
            origin.distance_squared(origin.clamp(s.bounds_min.into(), s.bounds_max.into()))
        };
        let first = inventory
            .iter()
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
            .unwrap();
        let mut sectors = Vec::new();
        for s in
            std::iter::once(first).chain(inventory.iter().filter(|s| {
                s.id != first.id && (distance(s) <= 45. * 45. || roads.contains(&s.id))
            }))
        {
            let entry = match worlds.entry(s.id) {
                Entry::Occupied(v) => v.into_mut(),
                Entry::Vacant(v) => {
                    let geometry = loader.collision_geometry(s.id)?;
                    let empty = geometry.triangles.is_empty() && geometry.walls.is_empty();
                    let world = rockport_world::ground_world::build(
                        geometry,
                        s,
                        &attributes,
                        vec![],
                        vec![],
                    )?;
                    v.insert((empty, Arc::new(world)))
                }
            };
            if s.id == first.id || !entry.0 {
                sectors.push(Arc::clone(&entry.1));
            }
        }
        let world = CollisionWorld::from_sectors(sectors)?;
        let at = career_spawn(origin, &world);
        assert_eq!(at.with_y(0.), origin.with_y(0.));
        for car in fixed.iter().copied().chain(
            garage
                .iter()
                .filter(|_| fixed.is_none())
                .map(String::as_str),
        ) {
            tested += 1;
            let config = configs[car];
            match Vehicle::spawn_with_config(&world, at, yaw, config) {
                Ok(car) => max_drop = max_drop.max(origin.y - car.state.position.y),
                Err(error) => failures.push(format!(
                    "{id} {car} sector {} at {origin:.2?}: {error}",
                    first.id
                )),
            }
        }
    }
    eprintln!(
        "{} markers, {} vehicles, {tested} placements, maximum descent {max_drop:.2} m",
        markers.len(),
        configs.len()
    );
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert_eq!(markers.len(), 145);
    Ok(())
}
