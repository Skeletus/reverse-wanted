//! Original-placement full BMW counterfactuals. No synchronized original-game parity.
#[allow(dead_code)]
#[path = "../../../analysis/m6.3/lightweight-prop-impact-stability/before-kernel-fixture.rs"]
mod before_kernel;
#[path = "support/m63_fixture.rs"]
mod fixture;
use glam::{Quat, Vec3};
use nfsmw_vehicle::{
    dynamic_props::VehicleFeedback,
    static_collision::{CollisionTriangle, Primitive},
    CollisionWorld, Input, Triangle, FIXED_DT,
};
use serde_json::json;
use std::{fs, path::PathBuf};
fn heading(q: [f32; 4], initial: Quat) -> f32 {
    let f = (initial.conjugate() * Quat::from_array(q)) * Vec3::Z;
    f.x.atan2(f.z).to_degrees()
}
fn body_bits(b: &nfsmw_vehicle::native_rigidbody::NativeRigidBody) -> Vec<u32> {
    b.position
        .iter()
        .chain(b.velocity.iter())
        .chain(b.angular_velocity.iter())
        .chain(b.quaternion.iter())
        .chain(b.orientation.iter())
        .chain(b.world_inverse_inertia.iter())
        .chain(b.local_inertia.iter())
        .chain(b.local_com_offset.iter())
        .chain(b.forces.force.iter())
        .chain(b.forces.torque.iter())
        .copied()
        .map(f32::to_bits)
        .chain([b.inverse_mass.to_bits(), b.awake as u32])
        .collect()
}
fn vehicle_bits(v: &nfsmw_vehicle::Vehicle) -> Vec<u32> {
    let mut bits = body_bits(&v.diagnostic_native_body().unwrap());
    let s = &v.state;
    bits.extend(
        s.position
            .to_array()
            .into_iter()
            .chain(s.velocity.to_array())
            .chain(s.angular_velocity.to_array())
            .chain([
                s.yaw,
                s.pitch,
                s.roll,
                s.speed,
                s.steering_angle,
                s.wheel_rotation,
                s.engine_rpm,
            ])
            .chain(s.front_steering)
            .chain(s.wheel_rotations)
            .map(f32::to_bits),
    );
    bits.extend([
        s.gear as u32,
        v.telemetry.grounded as u32,
        v.telemetry.collided as u32,
        v.telemetry.boundary_blocked as u32,
    ]);
    bits
}
fn main() -> fixture::Result<()> {
    let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("NFS_MW_ROOT required")?);
    let output = PathBuf::from(std::env::args().nth(1).ok_or("OUTPUT_NEW_JSON required")?);
    if output.exists()
        || fs::canonicalize(output.parent().ok_or("output parent")?)?
            .starts_with(fs::canonicalize(&root)?)
    {
        return Err("output must be new and outside original installation".into());
    }
    let flat = std::env::args().any(|s| s == "--flat");
    let mut results = vec![];
    for sector in [171, 744] {
        let mut f = fixture::load(&root, sector)?;
        assert!(
            !f.scene.meshes.is_empty(),
            "original source sector has no render meshes"
        );
        let source_id = f.source.identity.registration_offset as u64;
        let mut original = f
            .drive
            .props
            .bodies
            .iter()
            .find(|b| b.id == source_id)
            .ok_or("original body missing")?
            .clone();
        if flat {
            let [a, b, c, d] = [
                Vec3::new(-200., 0., 200.),
                Vec3::new(200., 0., 200.),
                Vec3::new(200., 0., -1000.),
                Vec3::new(-200., 0., -1000.),
            ];
            let road = [Triangle::new(a, b, c), Triangle::new(a, c, d)];
            f.drive.world = CollisionWorld::new(road.to_vec())?;
            f.drive.world.set_static_geometry(
                road.into_iter()
                    .enumerate()
                    .map(|(i, triangle)| CollisionTriangle {
                        owner: None,
                        triangle,
                        sector: 0,
                        resource: 0,
                        triangle_id: i as u32,
                        material: 0,
                    })
                    .collect(),
            )?;
            f.toward = nfsmw_vehicle::forward(0.);
            f.drive.vehicle.diagnostic_place_native(Vec3::ZERO, 0.)?;
            for _ in 0..180 {
                f.drive
                    .vehicle
                    .step(Input::default(), FIXED_DT, &f.drive.world);
            }
            let front = f
                .drive
                .vehicle
                .static_collision_primitives_world()
                .iter()
                .map(|s| match s {
                    Primitive::Box {
                        center,
                        rotation,
                        half,
                    } => center.dot(f.toward) + (rotation.conjugate() * f.toward).abs().dot(*half),
                    Primitive::Sphere { center, radius } => center.dot(f.toward) + radius,
                })
                .fold(f32::NEG_INFINITY, f32::max);
            original.body.position = (f.toward * (front + original.half.z + 0.08)
                + Vec3::Y * f.source.placed_center().y)
                .to_array();
            original.body.quaternion = Quat::IDENTITY.to_array();
            original.body.refresh_orientation();
        }
        let position = f.drive.vehicle.state.position;
        let yaw = f.drive.vehicle.state.yaw;
        let side = Vec3::Y.cross(f.toward);
        for kmh in [60., 120., 180., 220., 250.] {
            for offset in [-0.6, 0., 0.6] {
                let mut no_contact_bits = Vec::new();
                let mut impacted_bits = Vec::new();
                for mode in ["before", "after", "no_props", "far_prop"] {
                    f.drive
                        .vehicle
                        .diagnostic_place_native(position + side * offset, yaw)?;
                    for _ in 0..180 {
                        f.drive
                            .vehicle
                            .step(Input::default(), FIXED_DT, &f.drive.world);
                    }
                    f.drive
                        .vehicle
                        .diagnostic_initial_motion(f.toward * (kmh / 3.6), Vec3::ZERO)?;
                    let initial = f
                        .drive
                        .vehicle
                        .diagnostic_native_body()
                        .ok_or("body absent")?;
                    let initial_q = Quat::from_array(initial.quaternion);
                    let primitives: Vec<_> = f
                        .drive
                        .vehicle
                        .static_collision_primitives_world()
                        .into_iter()
                        .map(|s| match s {
                            Primitive::Box {
                                center,
                                rotation,
                                half,
                            } => Primitive::Box {
                                center: initial_q.conjugate()
                                    * (center - Vec3::from(initial.position)),
                                rotation: initial_q.conjugate() * rotation,
                                half,
                            },
                            Primitive::Sphere { center, radius } => Primitive::Sphere {
                                center: initial_q.conjugate()
                                    * (center - Vec3::from(initial.position)),
                                radius,
                            },
                        })
                        .collect();
                    let mut props = vec![original.clone()];
                    if mode == "far_prop" {
                        props[0].body.position[0] += 10000.;
                    }
                    let mut trace = vec![];
                    let mut max_heading = 0_f32;
                    let mut peak_yaw = 0_f32;
                    let mut prop_contacts = 0;
                    let mut static_contacts = 0;
                    let mut static_normal_impulse = 0_f32;
                    let mut static_friction_impulse = 0_f32;
                    for tick in 0..240 {
                        let old = f.drive.vehicle.diagnostic_native_body().unwrap();
                        let hits = if mode == "after" || mode == "far_prop" {
                            let report = f.drive.vehicle.step_with_props(
                                Input::default(),
                                FIXED_DT,
                                &f.drive.world,
                                &mut props,
                                f.source.gravity_y,
                            );
                            report.impacts.iter().map(|h|json!({"id":h.id,"fraction":h.fraction,"point":h.point.to_array(),"normal":h.normal.to_array(),"relative_normal_speed":h.relative_normal_speed,"relative_contact_velocity":h.relative_velocity.to_array(),"vehicle_pair_delta_omega":h.vehicle_delta_angular_velocity.to_array(),"prop_pair_delta_omega":h.prop_delta_angular_velocity.to_array(),"normal_impulse":h.impulse,"vehicle_pair_linear_impulse":h.vehicle_linear_impulse.to_array(),"prop_pair_linear_impulse":h.prop_linear_impulse.to_array(),"friction_impulse":[0.,0.,0.],"solver_iterations":1})).collect::<Vec<_>>()
                        } else {
                            f.drive
                                .vehicle
                                .step(Input::default(), FIXED_DT, &f.drive.world);
                            if mode == "before" {
                                let mut current = f.drive.vehicle.diagnostic_native_body().unwrap();
                                let mut frozen: Vec<_> = props
                                    .iter()
                                    .map(|p| before_kernel::DynamicBody {
                                        id: p.id,
                                        body: p.body.clone(),
                                        half: p.half,
                                        quiet_ticks: p.quiet_ticks,
                                    })
                                    .collect();
                                let report = before_kernel::step(
                                    &mut frozen,
                                    &mut current,
                                    &old,
                                    &primitives,
                                    &f.drive.world,
                                    FIXED_DT,
                                    f.source.gravity_y,
                                );
                                for (p, b) in props.iter_mut().zip(frozen) {
                                    p.body = b.body;
                                    p.quiet_ticks = b.quiet_ticks;
                                }
                                if !report.impacts.is_empty() {
                                    f.drive.vehicle.diagnostic_initial_motion(
                                        current.velocity.into(),
                                        current.angular_velocity.into(),
                                    )?;
                                    // Exact original step_with_props publication, including
                                    // chassis pitch/roll; the initial-motion helper alone
                                    // projects against horizontal heading instead.
                                    f.drive.vehicle.state.speed = current
                                        .velocity
                                        .iter()
                                        .enumerate()
                                        .map(|(i, v)| v * current.orientation[8 + i])
                                        .sum();
                                }
                                assert_eq!(
                                    body_bits(&f.drive.vehicle.diagnostic_native_body().unwrap()),
                                    body_bits(&current),
                                    "frozen baseline native-body writeback differs at tick {tick}"
                                );
                                report.impacts.iter().map(|h|json!({"id":h.id,"fraction":h.fraction,"point":h.point.to_array(),"normal":h.normal.to_array(),"relative_normal_speed":h.relative_normal_speed,"relative_contact_velocity":h.relative_velocity.to_array(),"vehicle_pair_delta_omega":h.vehicle_delta_angular_velocity.to_array(),"prop_pair_delta_omega":h.prop_delta_angular_velocity.to_array(),"normal_impulse":h.impulse,"vehicle_pair_linear_impulse":h.vehicle_linear_impulse.to_array(),"prop_pair_linear_impulse":h.prop_linear_impulse.to_array(),"friction_impulse":[0.,0.,0.],"solver_iterations":1})).collect::<Vec<_>>()
                            } else {
                                vec![]
                            }
                        };
                        let current = f.drive.vehicle.diagnostic_native_body().unwrap();
                        if mode == "after" {
                            impacted_bits.push(vehicle_bits(&f.drive.vehicle));
                        }
                        if mode == "no_props" {
                            no_contact_bits.push(vehicle_bits(&f.drive.vehicle));
                            if original.vehicle_feedback == VehicleFeedback::Unaffected {
                                assert_eq!(vehicle_bits(&f.drive.vehicle),impacted_bits[tick],"actual unaffected impact changed BMW trace sector{sector} speed{kmh} offset{offset} tick{tick}");
                            }
                        }
                        if mode == "far_prop" {
                            assert_eq!(vehicle_bits(&f.drive.vehicle),no_contact_bits[tick],"no-contact body bits changed sector{sector} speed{kmh} offset{offset} tick{tick}");
                        }
                        max_heading = max_heading.max(heading(current.quaternion, initial_q).abs());
                        peak_yaw = peak_yaw.max(current.angular_velocity[1].abs());
                        prop_contacts += hits.len();
                        let statics:Vec<_>=f.drive.vehicle.static_contacts().iter().filter(|c|c.normal_impulse>0.||c.tangent_impulse.length_squared()>0.).map(|c|{
     static_normal_impulse+=c.normal_impulse;static_friction_impulse+=c.tangent_impulse.length();static_contacts+=1;
     json!({"point":c.point.to_array(),"normal":c.normal.to_array(),"normal_impulse":c.normal_impulse,"friction_impulse":c.tangent_impulse.to_array(),"angular_impulse":c.angular_impulse.to_array(),"iterations":c.solver_iterations,"sector":c.sector,"resource":format!("{:08x}",c.resource),"triangle":c.triangle_id})
    }).collect();
                        if !hits.is_empty() || !statics.is_empty() || tick % 30 == 0 {
                            trace.push(json!({"tick":tick,"vehicle_position":current.position,"velocity":current.velocity,"omega":current.angular_velocity,"heading_deg":heading(current.quaternion,initial_q),"prop_position":props[0].body.position,"prop_velocity":props[0].body.velocity,"prop_omega":props[0].body.angular_velocity,"prop_contacts":hits,"static_contacts":statics,"boundary_blocked":f.drive.vehicle.telemetry.boundary_blocked}));
                        }
                        assert!(Vec3::from(current.position).is_finite());
                        assert!(Vec3::from(current.angular_velocity).is_finite());
                    }
                    let current = f.drive.vehicle.diagnostic_native_body().unwrap();
                    results.push(json!({"sector":sector,"source_id":source_id,"model":f.source.model_name,"original_position":f.source.original_pose.w_axis.to_array(),"mode":mode,"source_vehicle_unaffected":f.source.vehicle_unaffected,"loaded_vehicle_feedback":format!("{:?}",original.vehicle_feedback),"speed_kmh":kmh,"lateral_vehicle_offset_m":offset,"vehicle_mass":1./initial.inverse_mass,"vehicle_inertia":initial.local_inertia,"prop_mass":f.source.mass,"prop_inertia":f.source.local_inertia.to_array(),"initial_position":initial.position,"initial_prop_position":original.body.position,"synthetic_flat_road":flat,"initial_quaternion":initial.quaternion,"peak_yaw_rad_s":peak_yaw,"max_heading_deg":max_heading,"final_heading_deg":heading(current.quaternion,initial_q),"prop_contacts":prop_contacts,"static_contact_count":static_contacts,"static_normal_impulse_sum":static_normal_impulse,"static_friction_impulse_sum":static_friction_impulse,"prop_displacement":Vec3::from(props[0].body.position).distance(original.body.position.into()),"no_contact_bit_match":mode=="far_prop","actual_impact_bit_match":mode=="no_props" && original.vehicle_feedback==VehicleFeedback::Unaffected,"trace":trace}));
                    println!("{sector} {kmh} {offset} {mode}: yaw={peak_yaw} heading={max_heading} prop_contacts={prop_contacts} static_contacts={static_contacts}");
                }
            }
        }
    }
    fs::write(
        output,
        serde_json::to_vec_pretty(
            &json!({"baseline_writeback_exact":true,"synthetic_flat_road":flat,"scope":"Exact original cone/pylon placements and installed full BMW vehicle pipeline, original static world. Before replays frozen pre-fix coupling on body clone then restores resulting velocities and exact native-basis speed publication, asserting every native-body bit; after uses actual Vehicle::step_with_props. No-props counterfactual retains same static world. Vehicle starting pose and lateral offsets are diagnostic. 120Hz neutral-input 2s, not original-game parity.","cases":results}),
        )?,
    )?;
    Ok(())
}
