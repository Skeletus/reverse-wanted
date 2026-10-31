//! Synthetic geometry contracts using the installed BMW force path; NOT Rockport parity.
use glam::Vec3;
use nfsmw_render::{Driver, DrivingInput, Options};
use nfsmw_vehicle::{CollisionWorld, Triangle, FIXED_DT};
use std::{error::Error, io::Write, path::Path};

fn patch(out: &mut Vec<Triangle>, x0: f32, x1: f32, d0: f32, d1: f32, y0: f32, y1: f32) {
    let [a, b, c, d] = [
        Vec3::new(x0, y0, -d0),
        Vec3::new(x1, y0, -d0),
        Vec3::new(x1, y1, -d1),
        Vec3::new(x0, y1, -d1),
    ];
    out.extend([Triangle::new(a, b, c), Triangle::new(a, c, d)]);
}
fn geometry(case: &str) -> Vec<Triangle> {
    let mut t = Vec::new();
    match case {
        "flat_baseline" => patch(&mut t, -15., 15., -30., 350., 0., 0.),
        "gentle_uphill" => patch(&mut t, -15., 15., -30., 350., -1.5, 17.5),
        "gentle_downhill" => patch(&mut t, -15., 15., -30., 350., 1.5, -17.5),
        "flat_to_slope" => {
            patch(&mut t, -15., 15., -30., 25., 0., 0.);
            patch(&mut t, -15., 15., 25., 350., 0., 16.25);
        }
        "single_wheel_curb" => {
            patch(&mut t, -15., 0., -30., 350., 0., 0.);
            patch(&mut t, 0., 15., -30., 25., 0., 0.);
            patch(&mut t, 0., 15., 25., 350., 0.12, 0.12);
        }
        "two_wheel_curb" => {
            patch(&mut t, -15., 15., -30., 25., 0., 0.);
            patch(&mut t, -15., 15., 25., 350., 0.12, 0.12);
        }
        "road_edge_partial" => {
            patch(&mut t, -15., 0., -30., 350., 0., 0.);
            patch(&mut t, 0., 15., -30., 25., 0., 0.);
            patch(&mut t, 0., 15., 33., 350., -1., -1.);
        }
        "level_departure_landing" => {
            patch(&mut t, -15., 15., -30., 25., 0., 0.);
            patch(&mut t, -15., 15., 33., 350., -2., -2.);
        }
        "ramp_jump_landing" => {
            patch(&mut t, -15., 15., -30., 25., 0., 0.);
            patch(&mut t, -15., 15., 25., 35., 0., 2.);
            patch(&mut t, -15., 15., 43., 350., 0., 0.);
        }
        "repeated_loss_recovery" => {
            patch(&mut t, -15., 15., -30., 25., 0., 0.);
            patch(&mut t, -15., 15., 25., 55., -1., -1.);
            patch(&mut t, -15., 15., 55., 90., -2., -2.);
            patch(&mut t, -15., 15., 90., 350., -3., -3.);
        }
        _ => unreachable!(),
    }
    t
}
pub(crate) fn run(
    root: &Path,
    destination: &Path,
    mut options: Options,
) -> Result<(), Box<dyn Error>> {
    std::fs::create_dir_all(destination)?;
    let attributes = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN"))?;
    let profiles = crate::ground_materials::load(&attributes, [0x19db2f1e])?;
    let profile = profiles[&0x19db2f1e];
    let mut summary=String::from("SYNTHETIC GEOMETRY CONTRACTS, NOT ORIGINAL ROCKPORT OR GAMEPLAY PARITY. Installed BMW native parameters and original asphalt surface collection. 120 neutral settle ticks, then 960 full-throttle ticks at120Hz, yaw0, initial position(case_index*100,0,0), no subsequent state/velocity injection. Geometry units meters: slopes5%; curbs12cm at25m (right half or full width); half-road drop1m and full drop2m: depart25m, landing begins33m; jump ramp25..35m rising2m, landing starts43m at0m; repeated1m drops25/55/90m. Road halfwidth15m. Fixture dimensions are test inputs, not recovered physics constants.
");
    let cases = [
        "flat_baseline",
        "gentle_uphill",
        "gentle_downhill",
        "flat_to_slope",
        "single_wheel_curb",
        "two_wheel_curb",
        "road_edge_partial",
        "level_departure_landing",
        "ramp_jump_landing",
        "repeated_loss_recovery",
    ];
    let (mut scene, mut drive, _) = crate::drive::load(root)?;
    let mut render_triangles = Vec::new();
    for (i, case) in cases.iter().enumerate() {
        let offset = Vec3::X * (i as f32 * 100.);
        render_triangles.extend(
            geometry(case)
                .into_iter()
                .map(|t| Triangle::new(t.a + offset, t.b + offset, t.c + offset)),
        );
    }
    drive.diagnostic_ground_scene(&mut scene, &render_triangles)?;
    let mut frames = Vec::new();
    for (case_index, case) in cases.into_iter().enumerate() {
        let position = Vec3::X * (case_index as f32 * 100.);
        let triangles = geometry(case)
            .into_iter()
            .map(|t| Triangle::new(t.a + position, t.b + position, t.c + position))
            .collect::<Vec<_>>();
        drive.world = CollisionWorld::from_collision_surfaces(
            triangles.into_iter().map(|t| (t, Some(profile))).collect(),
            vec![],
        )?;
        drive
            .world
            .set_residency_bounds(Vec3::splat(-1000.), Vec3::splat(1000.))?;
        drive.vehicle.diagnostic_place_native(position, 0.)?;
        drive.reset();
        let input = DrivingInput {
            throttle: 1.,
            ..Default::default()
        };
        let frame_start = frames.len();
        let mut file = std::io::BufWriter::new(std::fs::File::create(
            destination.join(format!("{case}.csv")),
        )?);
        let mut header="time_s,px,py,pz,qx,qy,qz,qw,vx,vy,vz,angular_x,angular_y,angular_z,vertical_acceleration,airborne_duration,grounded_count,boundary,collision".to_string();
        for i in 0..4 {
            header.push_str(&format!(",w{i}_grounded,w{i}_query_valid,w{i}_retained_valid,w{i}_contact_x,w{i}_contact_y,w{i}_contact_z,w{i}_normal_x,w{i}_normal_y,w{i}_normal_z,w{i}_signed_distance,w{i}_compression,w{i}_vertical_velocity,w{i}_surface_key,w{i}_longitudinal_force,w{i}_lateral_force,w{i}_normal_load"));
        }
        writeln!(file, "{header}")?;
        let mut airborne = 0.;
        let mut max_airborne = 0.0_f32;
        let mut guards = 0;
        let mut max_accel = 0.0_f32;
        let mut contact_counts = [0usize; 5];
        let mut invalid_force = 0;
        let mut driving_start = position;
        let total_ticks = 1080;
        let capture_tick = 480;
        let mut airborne_events = 0;
        let mut landings = 0;
        let mut previous_contacts = 4;
        let mut captured_curb = false;
        let mut post_histogram = [0usize; 5];
        for tick in 0..total_ticks {
            let before = drive.vehicle.state.velocity.y;
            drive.step(
                if tick < 120 {
                    DrivingInput::default()
                } else {
                    input
                },
                FIXED_DT,
            );
            let state = &drive.vehicle.state;
            if tick == 119 {
                driving_start = state.position;
            }
            let pose = drive
                .vehicle
                .native_pose_diagnostics()
                .ok_or("native pose missing")?;
            if !state.position.is_finite()
                || !state.velocity.is_finite()
                || !state.angular_velocity.is_finite()
            {
                return Err(format!("{case}: nonfinite body").into());
            }
            let wheels = drive
                .vehicle
                .native_wheel_diagnostics()
                .ok_or("native wheels missing")?;
            let contacts = wheels.iter().filter(|w| w.grounded).count();
            contact_counts[contacts] += 1;
            if tick >= 120 {
                post_histogram[contacts] += 1;
                if contacts == 0 && previous_contacts > 0 {
                    airborne_events += 1;
                }
                if contacts > 0 && previous_contacts == 0 {
                    landings += 1;
                }
            }
            let raised = wheels
                .iter()
                .filter(|w| w.grounded && w.contact_point.is_some_and(|p| p[1] > 0.06))
                .count();
            let curb_event = !captured_curb
                && ((case == "single_wheel_curb" && raised == 1)
                    || (case == "two_wheel_curb" && raised == 2));
            captured_curb |= curb_event;
            let capture_event = tick >= 120
                && ((contacts == 0 && previous_contacts > 0)
                    || (contacts > 0 && previous_contacts == 0));
            previous_contacts = contacts;
            airborne = if contacts == 0 {
                airborne + FIXED_DT
            } else {
                0.
            };
            max_airborne = max_airborne.max(airborne);
            let acceleration = (state.velocity.y - before) / FIXED_DT;
            max_accel = max_accel.max(acceleration.abs());
            let blocked = drive.vehicle.telemetry.boundary_blocked;
            let collided = drive.vehicle.telemetry.collided;
            guards += usize::from(blocked || collided);
            let mut row = vec![(tick as f32 * FIXED_DT).to_string()];
            row.extend(state.position.to_array().map(|x| x.to_string()));
            row.extend(pose.quaternion.map(|x| x.to_string()));
            row.extend(state.velocity.to_array().map(|x| x.to_string()));
            row.extend(state.angular_velocity.to_array().map(|x| x.to_string()));
            row.extend([
                acceleration.to_string(),
                airborne.to_string(),
                contacts.to_string(),
                u8::from(blocked).to_string(),
                u8::from(collided).to_string(),
            ]);
            for w in wheels {
                if !w.grounded
                    && (w.longitudinal_force_n.abs() > 1e-4 || w.lateral_force_n.abs() > 1e-4)
                {
                    invalid_force += 1;
                }
                row.extend([
                    u8::from(w.grounded).to_string(),
                    u8::from(w.query_valid.unwrap_or(false)).to_string(),
                    u8::from(w.contact_valid).to_string(),
                ]);
                row.extend(
                    w.contact_point
                        .unwrap_or([f32::NAN; 3])
                        .map(|x| x.to_string()),
                );
                row.extend(
                    w.contact_normal
                        .unwrap_or([f32::NAN; 3])
                        .map(|x| x.to_string()),
                );
                row.extend([
                    w.signed_contact_distance_m.unwrap_or(f32::NAN).to_string(),
                    w.compression_m.to_string(),
                    w.wheel_point_velocity_mps[1].to_string(),
                    format!("{:08x}", w.surface_material_id.unwrap_or(0)),
                    w.longitudinal_force_n.to_string(),
                    w.lateral_force_n.to_string(),
                    w.normal_load_n.to_string(),
                ]);
            }
            writeln!(file, "{}", row.join(","))?;
            if curb_event
                || tick == capture_tick
                || (contacts == 0
                    && (airborne / FIXED_DT).round() as u32 == 15
                    && frames.len() - frame_start < 8)
                || (capture_event && frames.len() - frame_start < 8)
            {
                frames.push((
                    format!("{case}-tick-{tick}-contacts-{contacts}"),
                    drive.frame(),
                    drive.hud_frame(),
                ));
            }
        }
        let displacement = drive.vehicle.state.position - driving_start;
        summary.push_str(&format!("{case}:drive_displacement={displacement:?};{total_ticks} ticks; grounded-count histogram0..4={contact_counts:?}; post-settle histogram={post_histogram:?}; airborne_events={airborne_events}; landings={landings}; max_airborne_s={max_airborne}; max_abs_vertical_acceleration={max_accel}; guard_ticks={guards}; ungrounded_nonzero_tire_force_samples={invalid_force}\n"));
    }
    std::fs::write(destination.join("RESULTS.txt"), summary)?;
    options.capture_dir = Some(destination.into());
    nfsmw_render::capture_driving_frames(scene, options, frames, drive.hud_assets())?;
    Ok(())
}
