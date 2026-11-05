//! Original Rockport geometry validation of the isolated M6.2 body adapter.
//! This is NOT a complete driving/suspension or original-executable comparison.
use glam::{Quat, Vec3};
use nfsmw_vehicle::{
    native_rigidbody::{
        native_model_half_extents, native_racer_inertia, NativeForceAccumulator, NativeRigidBody,
    },
    static_collision::{resolve, Contact},
    CollisionWorld,
};
use rockport_assets::sector::{SectorInfo, SectorLoader};
use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    path::PathBuf,
    sync::Arc,
    time::Instant,
};

fn body(position: Vec3, rotation: Quat, velocity: Vec3) -> NativeRigidBody {
    // Values independently recovered in analysis/m5/rigidbody-findings.md.
    let half = native_model_half_extents([938, 621, 2284]);
    let mut b = NativeRigidBody {
        position: position.to_array(),
        velocity: velocity.to_array(),
        angular_velocity: [0.; 3],
        quaternion: rotation.to_array(),
        orientation: [0.; 16],
        world_inverse_inertia: [0.; 16],
        local_inertia: native_racer_inertia(1300., half, [1., 2., 1.]),
        local_com_offset: [0.; 3],
        inverse_mass: 1. / 1300.,
        forces: NativeForceAccumulator::default(),
        awake: true,
    };
    b.refresh_orientation();
    b
}
fn load(
    loader: &mut SectorLoader,
    info: &SectorInfo,
    attributes: &[u8],
) -> Result<Arc<CollisionWorld>, Box<dyn std::error::Error>> {
    Ok(Arc::new(rockport_world::ground_world::build(
        loader.collision_geometry(info.id)?,
        info,
        attributes,
        vec![],
        vec![],
    )?))
}
fn query(
    world: &CollisionWorld,
    before: Vec3,
    after: Vec3,
    half: Vec3,
) -> Vec<nfsmw_vehicle::static_collision::CollisionTriangle> {
    let radius = Vec3::splat(half.length());
    world.static_triangles_near(before.min(after) - radius, before.max(after) + radius)
}
fn row(
    out: &mut impl Write,
    label: &str,
    tick: usize,
    b: &NativeRigidBody,
    contacts: &[Contact],
    candidates: usize,
    micros: u128,
) -> std::io::Result<()> {
    if contacts.is_empty() {
        writeln!(out,"{label}\t{tick}\t{:?}\t{:?}\t{:?}\t{:?}\t0\t-\t-\t-\t-\t-\t-\t-\t-\t-\t{candidates}\t{micros}\t-",b.position,b.quaternion,b.velocity,b.angular_velocity)?;
    }
    for c in contacts {
        writeln!(out,"{label}\t{tick}\t{:?}\t{:?}\t{:?}\t{:?}\t{}\t{:?}\t{:?}\t{}\t{}\t{:?}\t{:08x}\t{}\t{}\t{}\t{candidates}\t{micros}\t{:?}",b.position,b.quaternion,b.velocity,b.angular_velocity,contacts.len(),c.point.to_array(),c.normal.to_array(),c.penetration,c.normal_impulse,c.tangent_impulse.to_array(),c.material,c.sector,c.resource,c.triangle_id,c.relative_velocity.to_array())?;
    }
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let output = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("analysis/m6.2/validation"));
    fs::create_dir_all(&output)?;
    let mut trace = BufWriter::new(File::create(output.join("original-body-telemetry.tsv"))?);
    writeln!(trace,"scenario\ttick\tposition\tquaternion\tvelocity\tangular_velocity\tcontacts\tpoint\tnormal\tpenetration\tnormal_impulse\ttangent_impulse\tmaterial\tsector\tresource\ttriangle\tcandidates\tquery_us\trelative_contact_velocity")?;
    let mut report = BufWriter::new(File::create(output.join("original-body-results.txt"))?);
    writeln!(report,"ORIGINAL GEOMETRY + ISOLATED BODY. No suspension, tires, audio, GPU, gameplay or matched executable validation. BMW recovered mass 1300, bounds [938,621,2284]*native .001, inertia scales [1,2,1], initial COM zero. Provisional OBB/impulse policy.")?;
    let mut loader = SectorLoader::new(&root)?;
    let inventory = loader.streaming_inventory()?;
    let attributes = fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?;
    let ids = [141, 1957, 551, 1763, 749, 944, 1053];
    let mut worlds = Vec::new();
    for id in ids {
        let info = inventory
            .iter()
            .find(|s| s.id == id)
            .ok_or("sector absent")?;
        worlds.push((id, load(&mut loader, info, &attributes)?));
    }
    let half = Vec3::from_array(native_model_half_extents([938, 621, 2284]));
    let mut failures = 0;
    let mut timings = Vec::new();
    let mut solver_timings = Vec::new();
    for (id, world) in &worlds {
        let info = inventory.iter().find(|s| s.id == *id).unwrap();
        let min = Vec3::from_array(info.bounds_min) - Vec3::splat(100.);
        let max = Vec3::from_array(info.bounds_max) + Vec3::splat(100.);
        let original = world.static_triangles_near(min, max);
        let duplicate = CollisionWorld::from_sectors(vec![world.clone(), world.clone()])?;
        let mut reload = SectorLoader::new(&root)?;
        let reloaded = load(&mut reload, info, &attributes)?;
        let same = |v: Vec<nfsmw_vehicle::static_collision::CollisionTriangle>| {
            format!("{v:?}") == format!("{original:?}")
        };
        let dedup = same(duplicate.static_triangles_near(min, max));
        let revisit = same(reloaded.static_triangles_near(min, max));
        writeln!(
            report,
            "sector {id}: triangles={} duplicate-dedup={dedup} independent-reload={revisit}",
            original.len()
        )?;
        if !dedup || !revisit {
            failures += 1;
        }
        let mut walls: Vec<_> = original
            .iter()
            .filter_map(|s| {
                let t = s.triangle;
                let cross = (t.b - t.a).cross(t.c - t.a);
                let normal = cross.normalize_or_zero();
                let height = t.a.y.max(t.b.y).max(t.c.y) - t.a.y.min(t.b.y).min(t.c.y);
                (normal.y.abs() < 0.1 && height > 1.5 && cross.length() > 10.).then_some((
                    s,
                    cross.length(),
                    normal,
                ))
            })
            .collect();
        walls.sort_by(|a, b| b.1.total_cmp(&a.1));
        let Some((selected, _, face_normal)) = walls.first() else {
            writeln!(
                report,
                "sector {id}: NO qualifying vertical triangle; impact coverage unavailable"
            )?;
            continue;
        };
        let t = selected.triangle;
        let target = (t.a + t.b + t.c) / 3.;
        let normal = Vec3::new(face_normal.x, 0., face_normal.z).normalize();
        let tangent = Vec3::Y.cross(normal);
        for (name, speed, yaw_offset, slide) in [
            ("low-front", 2., 0., 0.),
            ("high-front", 80., 0., 0.),
            ("rear", 20., std::f32::consts::PI, 0.),
            ("side", 20., std::f32::consts::FRAC_PI_2, 0.),
            ("oblique", 20., 0.35, 8.),
            ("persistent", 5., 0., 0.),
        ] {
            let yaw = (-normal.x).atan2(-normal.z) + yaw_offset;
            let rotation = Quat::from_rotation_y(yaw);
            let extent = half.dot(Vec3::new(
                normal.dot(rotation * Vec3::X).abs(),
                normal.dot(rotation * Vec3::Y).abs(),
                normal.dot(rotation * Vec3::Z).abs(),
            ));
            let mut b = body(
                target + normal * (extent + 0.01),
                rotation,
                -normal * speed + tangent * slide,
            );
            let label = format!("sector-{id}-{name}");
            let mut contacts_total = 0;
            let mut max_pen: f32 = 0.;
            let mut unstable = false;
            for tick in 0..if name == "persistent" { 120 } else { 12 } {
                if name == "persistent" {
                    b.forces.force = (-normal * 10000.).to_array();
                }
                let previous = b.clone();
                b.integrate(1. / 120.);
                let start = Instant::now();
                let candidates = query(
                    world,
                    Vec3::from_array(previous.position),
                    Vec3::from_array(b.position),
                    half,
                );
                let elapsed = start.elapsed().as_nanos();
                timings.push(elapsed);
                let solver_start = Instant::now();
                let contacts = resolve(&mut b, &previous, half, &candidates, 1. / 120.);
                solver_timings.push(solver_start.elapsed().as_nanos());
                contacts_total += contacts.len();
                for c in &contacts {
                    max_pen = max_pen.max(c.penetration);
                }
                unstable |= b
                    .position
                    .iter()
                    .chain(b.velocity.iter())
                    .chain(b.angular_velocity.iter())
                    .any(|x| !x.is_finite());
                row(
                    &mut trace,
                    &label,
                    tick,
                    &b,
                    &contacts,
                    candidates.len(),
                    elapsed / 1000,
                )?;
            }
            let stayed_on_side = (Vec3::from_array(b.position) - target).dot(normal) >= -0.02;
            let pass = contacts_total > 0 && !unstable && stayed_on_side;
            if !pass {
                failures += 1;
            }
            writeln!(report,"{label}: pass={pass} contacts={contacts_total} max-penetration={max_pen:.6} stayed-on-initial-side={stayed_on_side} selected-model={} triangle={} position={:?} velocity={:?}",selected.resource,selected.triangle_id,b.position,b.velocity)?;
        }
    }
    // Geometry-clearance traversal of repaired checkpoints in both directions.
    // Query actual road height at every step; this is not simulated suspension.
    for (name, p, along, ids) in [
        (
            "highlands",
            Vec3::new(1713.98, 225.654, -4314.65),
            Vec3::new(0.913, 0., 0.408),
            vec![749],
        ),
        (
            "highway4",
            Vec3::new(151.33, 219.214, -2030.25),
            Vec3::new(0.717, 0., 0.697),
            vec![944, 1053],
        ),
    ] {
        let world = CollisionWorld::from_sectors(
            worlds
                .iter()
                .filter(|(id, _)| ids.contains(id))
                .map(|(_, w)| w.clone())
                .collect(),
        )?;
        for sign in [-1., 1.] {
            let direction = along.normalize() * sign;
            let rotation = Quat::from_rotation_y(direction.x.atan2(direction.z));
            let mut blocked = 0;
            let mut missing_ground = 0;
            for tick in 0..80 {
                let a = p + direction * (-8. + tick as f32 * 0.2);
                let z = p + direction * (-8. + (tick + 1) as f32 * 0.2);
                let Some(ha) = world.ground_height(a + Vec3::Y, 0.2, 3.) else {
                    missing_ground += 1;
                    continue;
                };
                let Some(hb) = world.ground_height(z + Vec3::Y, 0.2, 3.) else {
                    missing_ground += 1;
                    continue;
                };
                let previous = body(Vec3::new(a.x, ha + 0.9, a.z), rotation, direction * 24.);
                let mut b = previous.clone();
                b.position = [z.x, hb + 0.9, z.z];
                let candidates = query(
                    &world,
                    Vec3::from_array(previous.position),
                    Vec3::from_array(b.position),
                    half,
                );
                let contacts = resolve(&mut b, &previous, half, &candidates, 1. / 120.);
                if !contacts.is_empty() {
                    blocked += 1;
                }
                row(
                    &mut trace,
                    &format!("tunnel-{name}-{sign}"),
                    tick,
                    &b,
                    &contacts,
                    candidates.len(),
                    0,
                )?;
            }
            let pass = blocked == 0 && missing_ground == 0;
            if !pass {
                failures += 1;
            }
            writeln!(report,"tunnel-{name}-{sign}: pass={pass} blocked-steps={blocked}/80 missing-ground={missing_ground}; 16m swept clearance at measured ground +0.9m, not runtime driving")?;
        }
    }
    timings.sort_unstable();
    solver_timings.sort_unstable();
    if !timings.is_empty() {
        writeln!(report,"query cost ns p50={} p95={} max={} samples={} (development optimized vehicle/world, not whole-frame benchmark)",timings[timings.len()/2],timings[timings.len()*95/100],timings[timings.len()-1],timings.len())?;
    }
    if !solver_timings.is_empty() {
        writeln!(report,"solver cost ns p50={} p95={} max={} samples={} (isolated body contacts, concurrent build/system load not controlled)",solver_timings[solver_timings.len()/2],solver_timings[solver_timings.len()*95/100],solver_timings[solver_timings.len()-1],solver_timings.len())?;
    }
    writeln!(report,"FAILED CHECKS={failures}. District names are not inferred from numeric sector IDs. No claim of all-world coverage or full driving validation.")?;
    report.flush()?;
    trace.flush()?;
    println!(
        "Validation artifacts: {}. Failed checks: {failures}",
        output.display()
    );
    if failures > 0 {
        return Err("original-body validation reported failures; inspect artifacts".into());
    }
    Ok(())
}
