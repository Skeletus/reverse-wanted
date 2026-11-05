//! Reproducible road transitions on installed Rockport geometry.
use glam::Vec3;
use nfsmw_vehicle::{CollisionWorld, Vehicle, FIXED_DT};
use std::{fs, io::Write, path::PathBuf};

// Asphalt and dirt triangle centroids from the original collision inventory.
const DIRT_ROUTES: [(u32, Vec3, Vec3); 3] = [
    (
        1666,
        Vec3::new(4830., 11.385417, -862.4167),
        Vec3::new(4835., 11.817058, -864.75),
    ),
    (
        1811,
        Vec3::new(4669.125, 5.3007813, -606.2917),
        Vec3::new(4674.4165, 5.3971353, -608.5),
    ),
    (
        1844,
        Vec3::new(4449.9585, 13.656901, -1394.9584),
        Vec3::new(4453.4585, 13.651692, -1399.2916),
    ),
];
const SPEEDS: [f32; 5] = [20., 60., 100., 160., 200.];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let mut args = std::env::args().skip(1);
    let mut output = fs::File::create(args.next().ok_or("output TSV required")?)?;
    let mode = args.next().unwrap_or_else(|| "oblique".into());
    if !matches!(mode.as_str(), "oblique" | "square" | "return" | "dirt") {
        return Err("expected oblique, square, return or dirt".into());
    }
    let (_, drive, _) = rockport_runtime::drive::load(&root)?;
    let mut loader = rockport_assets::sector::SectorLoader::new(&root)?;
    let inventory = loader.streaming_inventory()?;
    let attributes = fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?;
    let mut vehicle = drive.vehicle;
    writeln!(output, "sector\ttriangle\tspeed_kmh\ttick\tstart\tdirection\tposition\tvelocity\tacceleration\tomega\tcontacts\twheels\tsuspension")?;
    let sectors = if mode == "dirt" {
        DIRT_ROUTES.iter().map(|route| route.0).collect()
    } else {
        vec![141, 749, 944, 1053]
    };
    for id in sectors {
        let info = inventory
            .iter()
            .find(|info| info.id == id)
            .ok_or("sector")?;
        let world = rockport_world::ground_world::build(
            loader.collision_geometry(id)?,
            info,
            &attributes,
            vec![],
            vec![],
        )?;
        if let Some(&(_, start, dirt)) = DIRT_ROUTES.iter().find(|route| route.0 == id) {
            let source = world
                .static_triangles_near(dirt - Vec3::splat(0.02), dirt + Vec3::splat(0.02))
                .into_iter()
                .filter(|source| source.material == 0xd929e923)
                .min_by(|a, b| {
                    let distance = |t: nfsmw_vehicle::Triangle| {
                        ((t.a + t.b + t.c) / 3.).distance_squared(dirt)
                    };
                    distance(a.triangle).total_cmp(&distance(b.triangle))
                })
                .ok_or("dirt fixture triangle missing")?;
            let direction = ((dirt - start) * Vec3::new(1., 0., 1.)).normalize();
            for speed in SPEEDS {
                run(
                    &mut vehicle,
                    &world,
                    id,
                    source.triangle_id,
                    start,
                    direction,
                    speed,
                    &mut output,
                )?;
            }
            continue;
        }
        let bounds = (
            Vec3::from_array(info.bounds_min),
            Vec3::from_array(info.bounds_max),
        );
        let mut selected = 0;
        for source in world.static_triangles_near(bounds.0, bounds.1) {
            if source.triangle_id & 0x8000_0000 != 0 {
                continue;
            }
            let t = source.triangle;
            if (t.b - t.a).cross(t.c - t.a).normalize_or_zero().y.abs() < 0.5 {
                continue;
            }
            let edge = t.b - t.a;
            if edge.length() < 3. {
                continue;
            }
            let midpoint = (t.a + t.b) * 0.5;
            let side = Vec3::Y.cross(edge).normalize_or_zero();
            let (high, low) = if side.dot(t.c - midpoint) > 0. {
                (side, -side)
            } else {
                (-side, side)
            };
            let Some(lower) = world.ground_height(midpoint + low * 0.2, 0.02, 0.5) else {
                continue;
            };
            if !(0.055..=0.25).contains(&(midpoint.y - lower)) {
                continue;
            }
            let oblique = (high + Vec3::Y.cross(high) * 0.7).normalize();
            let (direction, reference_height) = match mode.as_str() {
                "square" => (high, lower),
                "return" => (-oblique, midpoint.y),
                _ => (oblique, lower),
            };
            let start = midpoint - direction * 3.5;
            let Some(height) = world.ground_height(start, 0.25, 0.7) else {
                continue;
            };
            if (height - reference_height).abs() > 0.08 {
                continue;
            }
            let start = Vec3::new(start.x, height, start.z);
            for speed in SPEEDS {
                run(
                    &mut vehicle,
                    &world,
                    id,
                    source.triangle_id,
                    start,
                    direction,
                    speed,
                    &mut output,
                )?;
            }
            selected += 1;
            if selected == 4 {
                break;
            }
        }
        eprintln!("sector {id}: {selected} transitions");
    }
    Ok(())
}
#[allow(clippy::too_many_arguments)]
fn run(
    vehicle: &mut Vehicle,
    world: &CollisionWorld,
    sector: u32,
    triangle: u32,
    start: Vec3,
    direction: Vec3,
    speed: f32,
    output: &mut impl Write,
) -> Result<(), Box<dyn std::error::Error>> {
    vehicle.diagnostic_place_native(start, (-direction.x).atan2(-direction.z))?;
    let mut velocity = direction * (speed / 3.6);
    vehicle.diagnostic_initial_motion(velocity, Vec3::ZERO)?;
    let ticks = (8. / (velocity.length() * FIXED_DT)).ceil() as usize;
    for tick in 0..ticks {
        vehicle.step(Default::default(), FIXED_DT, world);
        let state = vehicle.state;
        let acceleration = (state.velocity - velocity) / FIXED_DT;
        velocity = state.velocity;
        writeln!(output, "{sector}\t{triangle}\t{speed}\t{tick}\t{start:?}\t{direction:?}\t{:?}\t{velocity:?}\t{acceleration:?}\t{:?}\t{:?}\t{:?}\t{:?}",
            state.position, state.angular_velocity, vehicle.static_contacts(),
            vehicle.native_wheel_diagnostics(), vehicle.suspension_displacements())?;
    }
    Ok(())
}
