//! Installed BMW/prop data in a controlled force-free coupling fixture.
//! Diagnostic placements and coasting headings are not original-game trajectories.
use glam::{Quat, Vec3};
use nfsmw_vehicle::{
    dynamic_props::{self, DynamicBody, VehicleFeedback},
    native_rigidbody::{NativeForceAccumulator, NativeRigidBody},
    static_collision::Primitive,
    CollisionWorld, FIXED_DT,
};
use rockport_assets::sector::SectorLoader;
use serde_json::json;
use std::{fs, path::PathBuf};

#[allow(dead_code)]
#[path = "../../../analysis/m6.3/lightweight-prop-impact-stability/before-kernel-fixture.rs"]
mod before_kernel;
struct ProbeHit {
    id: u64,
    fraction: f32,
    point: Vec3,
    normal: Vec3,
    relative_normal_speed: f32,
    relative_velocity: Vec3,
    vehicle_delta_angular_velocity: Vec3,
    prop_delta_angular_velocity: Vec3,
    impulse: f32,
    vehicle_linear_impulse: Vec3,
    prop_linear_impulse: Vec3,
}
struct ProbeReport {
    impacts: Vec<ProbeHit>,
    world_contacts: usize,
}
macro_rules! probe_report {
    ($r:expr) => {{
        let r = $r;
        ProbeReport {
            world_contacts: r.world_contacts.len(),
            impacts: r
                .impacts
                .iter()
                .map(|h| ProbeHit {
                    id: h.id,
                    fraction: h.fraction,
                    point: h.point,
                    normal: h.normal,
                    relative_normal_speed: h.relative_normal_speed,
                    relative_velocity: h.relative_velocity,
                    vehicle_delta_angular_velocity: h.vehicle_delta_angular_velocity,
                    prop_delta_angular_velocity: h.prop_delta_angular_velocity,
                    impulse: h.impulse,
                    vehicle_linear_impulse: h.vehicle_linear_impulse,
                    prop_linear_impulse: h.prop_linear_impulse,
                })
                .collect(),
        }
    }};
}
fn probe_step(
    before: bool,
    props: &mut [DynamicBody],
    car: &mut NativeRigidBody,
    old: &NativeRigidBody,
    primitives: &[Primitive],
    world: &CollisionWorld,
    response: dynamic_props::CollisionResponse,
) -> ProbeReport {
    if before {
        let mut frozen: Vec<_> = props
            .iter()
            .map(|p| before_kernel::DynamicBody {
                id: p.id,
                body: p.body.clone(),
                half: p.half,
                quiet_ticks: p.quiet_ticks,
            })
            .collect();
        let report = before_kernel::step(&mut frozen, car, old, primitives, world, FIXED_DT, 0.);
        for (p, f) in props.iter_mut().zip(frozen) {
            p.body = f.body;
            p.quiet_ticks = f.quiet_ticks;
        }
        probe_report!(report)
    } else {
        probe_report!(dynamic_props::step_with_vehicle_response(
            props, car, old, primitives, world, FIXED_DT, 0., response
        ))
    }
}
fn heading(body: &NativeRigidBody, initial: Quat) -> f32 {
    let relative = initial.conjugate() * Quat::from_array(body.quaternion);
    let forward = relative * Vec3::Z;
    forward.x.atan2(forward.z).to_degrees()
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
    let before_mode = !std::env::args().any(|s| s == "--after");
    let full_catalog = std::env::args().any(|s| s == "--full-catalog");
    let dense = std::env::args().any(|s| s == "--dense");
    if dense && (before_mode || full_catalog) {
        return Err("--dense requires --after and the cone/pylon catalog".into());
    }
    if full_catalog && before_mode {
        return Err("--full-catalog requires --after".into());
    }
    let output = PathBuf::from(std::env::args().nth(1).ok_or("OUTPUT_NEW_JSON required")?);
    if output.exists() {
        return Err("refusing to overwrite telemetry".into());
    }
    let parent = output.parent().ok_or("output parent required")?;
    if fs::canonicalize(parent)?.starts_with(fs::canonicalize(&root)?) {
        return Err("original installation is read only".into());
    }
    let (_, mut drive, _) = rockport_runtime::drive::load(&root)?;
    drive.vehicle.diagnostic_place_native(Vec3::ZERO, 0.)?;
    let template = drive
        .vehicle
        .diagnostic_native_body()
        .ok_or("native body absent")?;
    let response = drive
        .vehicle
        .diagnostic_collision_response()
        .ok_or("response missing")?;
    let q = Quat::from_array(template.quaternion);
    let p = Vec3::from(template.position);
    let primitives: Vec<_> = drive
        .vehicle
        .static_collision_primitives_world()
        .into_iter()
        .map(|s| match s {
            Primitive::Box {
                center,
                rotation,
                half,
            } => Primitive::Box {
                center: q.conjugate() * (center - p),
                rotation: q.conjugate() * rotation,
                half,
            },
            Primitive::Sphere { center, radius } => Primitive::Sphere {
                center: q.conjugate() * (center - p),
                radius,
            },
        })
        .collect();
    let toward = nfsmw_vehicle::forward(0.);
    let side = Vec3::Y.cross(toward);
    // Full-catalog coupling diagnostics align collision centers vertically so
    // low scraps and high-pivot props actually exercise the pair solver. This
    // is explicitly a test placement, not a change to their original world pose.
    let contact_height = primitives
        .iter()
        .map(|s| match s {
            Primitive::Box { center, .. } | Primitive::Sphere { center, .. } => center.y,
        })
        .sum::<f32>()
        / primitives.len().max(1) as f32;
    let front = drive
        .vehicle
        .static_collision_primitives_world()
        .iter()
        .map(|s| match s {
            Primitive::Box {
                center,
                rotation,
                half,
            } => center.dot(toward) + (rotation.conjugate() * toward).abs().dot(*half),
            Primitive::Sphere { center, radius } => center.dot(toward) + radius,
        })
        .fold(f32::NEG_INFINITY, f32::max);
    let mut loader = SectorLoader::new(&root)?;
    let catalog = loader.prop_catalog();
    let world = CollisionWorld::empty_resident_sector(Vec3::splat(-10000.), Vec3::splat(10000.))?;
    let mut cases = vec![];
    struct Source {
        model_name: String,
        attribute_key: u32,
        collision_key: u32,
        mass: f32,
        local_inertia: Vec3,
        half_extents: Vec3,
        local_center: Vec3,
        vehicle_unaffected: bool,
        compound: Option<std::sync::Arc<rockport_assets::props::CompoundPropCollision>>,
    }
    let sources: Vec<Source> = if full_catalog {
        let mut unique = std::collections::BTreeMap::new();
        for section in loader.streaming_inventory()? {
            for source in loader.load_prop_registrations(section.id)? {
                if source.destruction.is_some() || source.barrel.is_some() {
                    continue;
                }
                unique
                    .entry((source.attribute_key, source.collision_key))
                    .or_insert(Source {
                        model_name: source.model_name,
                        attribute_key: source.attribute_key,
                        collision_key: source.collision_key,
                        mass: source.mass,
                        local_inertia: source.local_inertia,
                        half_extents: source.half_extents,
                        local_center: source.local_center,
                        vehicle_unaffected: source.vehicle_unaffected,
                        compound: source.compound,
                    });
            }
        }
        unique.into_values().collect()
    } else {
        catalog
            .archetypes
            .values()
            .map(|source| Source {
                model_name: source.model_name.into(),
                attribute_key: rockport_assets::props::CONE_ATTRIBUTE_KEY,
                collision_key: source.collision_key,
                mass: source.mass,
                local_inertia: source.local_inertia,
                half_extents: source.half_extents,
                local_center: source.local_center,
                vehicle_unaffected: source.vehicle_unaffected,
                compound: None,
            })
            .collect()
    };
    for source in sources {
        let speeds: &[f32] = if dense {
            &[250.]
        } else if full_catalog {
            &[20., 60., 120.]
        } else {
            &[60., 120., 180., 220., 250.]
        };
        let approaches: &[(f32, f32)] = if dense {
            &[(0., 0.)]
        } else if full_catalog {
            &[(0., 0.), (1.1, 0.), (0., 0.6)]
        } else {
            &[(-1.1, 0.), (0., 0.), (1.1, 0.)]
        };
        for &kmh in speeds {
            for &(offset, oblique) in approaches {
                let controls = [
                    (1, 1., "single"),
                    (5, 1., "row5"),
                    (1, 10., "heavy_control"),
                    (1, 1., "two_way_control"),
                ];
                let dense_controls = [
                    (1, 1., "single"),
                    (5, 1., "row5"),
                    (10, 1., "row10"),
                    (25, 1., "row25"),
                    (50, 1., "row50"),
                    (100, 1., "row100"),
                ];
                for &(count, mass_scale, label) in if dense {
                    &dense_controls[..]
                } else if full_catalog {
                    &controls[..1]
                } else {
                    &controls[..]
                } {
                    let mut car = template.clone();
                    car.velocity = (toward * (kmh / 3.6)).to_array();
                    car.angular_velocity = [0.; 3];
                    car.forces = NativeForceAccumulator::default();
                    car.awake = true;
                    let mut props: Vec<_> = (0..count)
                        .map(|i| {
                            let prop_rotation = Quat::from_rotation_y(oblique);
                            let approach_extent = (prop_rotation.conjugate() * toward)
                                .abs()
                                .dot(source.half_extents);
                            let position = toward
                                * (front + approach_extent + 0.08 + i as f32 * 4.)
                                + side * offset
                                + Vec3::Y
                                    * if full_catalog {
                                        contact_height
                                    } else {
                                        source.local_center.y
                                    };
                            let mut b = NativeRigidBody {
                                position: position.to_array(),
                                velocity: [0.; 3],
                                angular_velocity: [0.; 3],
                                quaternion: prop_rotation.to_array(),
                                orientation: [0.; 16],
                                world_inverse_inertia: [0.; 16],
                                local_inertia: (source.local_inertia * mass_scale).to_array(),
                                local_com_offset: [0.; 3],
                                inverse_mass: 1. / (source.mass * mass_scale),
                                forces: NativeForceAccumulator::default(),
                                awake: false,
                            };
                            b.refresh_orientation();
                            let mut prop = DynamicBody::new(i as u64, b, source.half_extents);
                            if let Some(collision) = &source.compound {
                                rockport_runtime::props::apply_original_compound_collision(
                                    &mut prop, collision,
                                );
                            }
                            if !before_mode
                                && source.vehicle_unaffected
                                && (dense || matches!(label, "single" | "row5"))
                            {
                                prop.vehicle_feedback = VehicleFeedback::Unaffected;
                            }
                            prop
                        })
                        .collect();
                    let initial_props = props.clone();
                    let mut events = vec![];
                    let mut peak_yaw = 0_f32;
                    let mut max_heading = 0_f32;
                    let mut impulse_sum = 0_f32;
                    let mut max_probe_us = 0_f64;
                    let ticks = if dense { 720 } else { 240 };
                    for tick in 0..ticks {
                        let old = car.clone();
                        car.integrate(FIXED_DT);
                        let vehicle_before = car.clone();
                        let prop_before = props.clone();
                        let probe_start = dense.then(std::time::Instant::now);
                        let report = probe_step(
                            before_mode,
                            &mut props,
                            &mut car,
                            &old,
                            &primitives,
                            &world,
                            response,
                        );
                        if let Some(start) = probe_start {
                            max_probe_us = max_probe_us.max(start.elapsed().as_secs_f64() * 1e6);
                        }
                        if dense
                            && std::iter::once(&car)
                                .chain(props.iter().map(|prop| &prop.body))
                                .any(|body| {
                                    !body
                                        .position
                                        .iter()
                                        .chain(&body.quaternion)
                                        .chain(&body.velocity)
                                        .chain(&body.angular_velocity)
                                        .all(|value| value.is_finite())
                                })
                        {
                            return Err(format!("non-finite body in {label} at tick {tick}").into());
                        }
                        peak_yaw = peak_yaw.max(car.angular_velocity[1].abs());
                        max_heading = max_heading.max(heading(&car, q).abs());
                        for hit in &report.impacts {
                            let before = &prop_before.iter().find(|p| p.id == hit.id).unwrap().body;
                            let after = &props.iter().find(|p| p.id == hit.id).unwrap().body;
                            impulse_sum += hit.impulse;
                            events.push(json!({"tick":tick,"id":hit.id,"fraction":hit.fraction,"point":hit.point.to_array(),"normal":hit.normal.to_array(),"relative_normal_speed":hit.relative_normal_speed,"relative_contact_velocity":hit.relative_velocity.to_array(),"vehicle_pair_delta_omega":hit.vehicle_delta_angular_velocity.to_array(),"prop_pair_delta_omega":hit.prop_delta_angular_velocity.to_array(),"normal_impulse_scalar":hit.impulse,"vehicle_pair_linear_impulse":hit.vehicle_linear_impulse.to_array(),"prop_pair_linear_impulse":hit.prop_linear_impulse.to_array(),"friction_impulse":[0.,0.,0.],"vehicle_tick_linear_impulse":((Vec3::from(car.velocity)-Vec3::from(vehicle_before.velocity))/car.inverse_mass).to_array(),"vehicle_velocity_before":vehicle_before.velocity,"vehicle_velocity_after":car.velocity,"vehicle_omega_before":vehicle_before.angular_velocity,"vehicle_omega_after":car.angular_velocity,"prop_velocity_before":before.velocity,"prop_velocity_after":after.velocity,"prop_omega_before":before.angular_velocity,"prop_omega_after":after.angular_velocity,"contacts_in_tick":report.impacts.len(),"iterations_per_pair":1,"world_contacts":report.world_contacts,"heading_deg":heading(&car,q)}));
                        }
                    }
                    if dense {
                        let contacted = events
                            .iter()
                            .filter_map(|event| event["id"].as_u64())
                            .collect::<std::collections::BTreeSet<_>>()
                            .len();
                        if contacted != count || !impulse_sum.is_finite() {
                            return Err(format!(
                                "{label}: reached {contacted}/{count} props or had an invalid impulse"
                            )
                            .into());
                        }
                        println!(
                            "{} {label}: {} contacts, max probe {:.1} us",
                            source.model_name,
                            events.len(),
                            max_probe_us
                        );
                    }
                    let prop_results:Vec<_>=props.iter().zip(&initial_props).map(|(p,b)|json!({"id":p.id,"position":p.body.position,"velocity":p.body.velocity,"omega":p.body.angular_velocity,"quaternion":p.body.quaternion,"displacement":Vec3::from(p.body.position).distance(b.body.position.into())})).collect();
                    cases.push(json!({"kind":source.model_name,"attribute_key":format!("{:08x}",source.attribute_key),"collision_key":format!("{:08x}",source.collision_key),"case":label,"source_vehicle_unaffected":source.vehicle_unaffected,"vehicle_feedback":format!("{:?}",initial_props[0].vehicle_feedback),"speed_kmh":kmh,"offset_m":offset,"prop_oblique_radians":oblique,"count":count,"prop_mass":source.mass*mass_scale,"prop_inertia":(source.local_inertia*mass_scale).to_array(),"half_extents":source.half_extents.to_array(),"vehicle_mass":1./template.inverse_mass,"collision_inertia_scale":if before_mode {[1.,1.,1.]} else {response.inertia_scale.to_array()},"vehicle_inertia":template.local_inertia,"vehicle_com_offset":template.local_com_offset,"peak_yaw_rate_rad_s":peak_yaw,"max_heading_deg":max_heading,"final_heading_deg":heading(&car,q),"vehicle_final_velocity":car.velocity,"contact_count":events.len(),"normal_impulse_sum":impulse_sum,"props":prop_results,"events":events}));
                }
            }
        }
    }
    fs::write(
        output,
        serde_json::to_vec_pretty(
            &json!({"baseline_snapshot":before_mode,"full_catalog":full_catalog,"scope":"Controlled force-free chassis coupling using installed BMW native mass/inertia/compound collision and installed admitted movable prop data (cones/pylons by default, all admitted profiles with --full-catalog). Diagnostic placements, no road/tire forces, gravity0, 120Hz. Heavy control scales prop mass AND inertia10x; not an original supported archetype. Vehicle tick deltas can include multiple pair events. No original-game parity.","cases":cases}),
        )?,
    )?;
    Ok(())
}
