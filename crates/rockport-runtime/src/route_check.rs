//! Test-only steering along an exported original-road route; no teleport between sectors.
use crate::drive::Drive;
use glam::Vec3;
use nfsmw_render::{Driver, DrivingInput};
use std::{
    error::Error,
    path::Path,
    time::{Duration, Instant},
};

pub fn run(drive: &mut Drive, path: &Path, output: &Path) -> Result<(), Box<dyn Error>> {
    let mut points = Vec::new();
    for line in std::fs::read_to_string(path)?
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
    {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.len() < 4 {
            return Err("invalid road route row".into());
        }
        points.push((
            Vec3::new(fields[0].parse()?, fields[1].parse()?, fields[2].parse()?),
            fields[3].parse::<u32>()?,
        ));
    }
    if points.len() < 3 {
        return Err("route needs at least three points".into());
    }
    let warmup = Instant::now();
    while !drive.streaming_ready() {
        drive.headless_stream_poll();
        if warmup.elapsed() > Duration::from_secs(120) {
            return Err("initial streaming warmup timed out".into());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    if drive.vehicle.state.position.distance(points[0].0) > 5. {
        return Err("route must start at current spawn".into());
    }
    let heading = points[3.min(points.len() - 1)].0 - points[0].0;
    drive.vehicle.set_heading((-heading.x).atan2(-heading.z))?;
    let mut segment = 0usize;
    let mut fraction = 0.0_f32;
    let mut travelled = 0.;
    let mut last = drive.vehicle.state.position;
    let mut visited = std::collections::HashSet::new();
    let mut log=String::from("Original-road polyline driving, fixed120Hz. Diagnostic controller revision2: monotonic nearest-segment progress,3m arc-length lookahead,3m/s target(2m/s for sharp turns). Replaces7m radial waypoint skipping which cut the sector150 intersection inside its sidewalk railing. Original waypoints and vehicle/obstacle/ground algorithms unchanged; no teleport after spawn.\n");
    let mut stuck = 0usize;
    let mut ground_metrics = GroundMetrics::default();
    // Full-map routes exceed the old ten-minute Rosewood fixture limit.
    // Allow measured route length at a conservative 3m/s plus warmup/turns.
    let route_length: f32 = points.windows(2).map(|p| p[0].0.distance(p[1].0)).sum();
    let max_seconds = (route_length / 2. + 120.).ceil().clamp(600., 7200.) as usize;
    for tick in 0..120 * max_seconds {
        drive.headless_stream_poll();
        let p = drive.vehicle.state.position;
        let previous_segment = segment;
        (segment, fraction) = progress(&points, p, segment, fraction);
        for point in &points[previous_segment..=segment] {
            visited.insert(point.1);
        }
        let (target, next) = lookahead(&points, segment, fraction, 3.);
        if tick % 120 == 0 {
            log.push_str(&format!(
                "waypoint={next},segment={segment},fraction={fraction},target={target:?},{}\n",
                drive.telemetry()
            ));
        }
        if tick % 1200 == 0 {
            std::fs::write(output, &log)?;
        }
        if segment >= points.len() - 2 && p.distance(points.last().unwrap().0) < 2. {
            visited.insert(points[next].1);
            log.push_str(&format!(
                "PASS distance={travelled:.2},sectors={visited:?}\n"
            ));
            log.push_str(&ground_metrics.summary());
            std::fs::write(output, log)?;
            if visited.len() < 2 {
                return Err("route did not cross multiple original sectors".into());
            }
            return Ok(());
        }
        // The accelerated headless simulation may outrun disk decoding: wait for
        // already-requested work, without changing position or selecting a scene.
        if !drive.sector_resident(points[next].1) {
            let wait = Instant::now();
            while !drive.sector_resident(points[next].1) && wait.elapsed() < Duration::from_secs(60)
            {
                drive.headless_stream_poll();
                std::thread::sleep(Duration::from_millis(10));
            }
            if !drive.sector_resident(points[next].1) {
                log.push_str(&format!(
                    "FAIL sector {} unavailable at waypoint {next}: {}\n",
                    points[next].1,
                    drive.telemetry()
                ));
                log.push_str(&ground_metrics.summary());
                std::fs::write(output, log)?;
                return Err("route sector did not become resident within 60 seconds".into());
            }
        }
        let delta = target - p;
        let wanted = (-delta.x).atan2(-delta.z);
        let error = (wanted - drive.vehicle.state.yaw + std::f32::consts::PI)
            .rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        let target_speed = if error.abs() > 0.45 { 2. } else { 3. };
        drive.step(
            DrivingInput {
                // Test controller uses full accelerator pulses to reach its
                // target; partial-throttle creep is a separate M5 discrepancy.
                throttle: if drive.vehicle.state.speed < target_speed {
                    1.0
                } else {
                    0.
                },
                brake: if drive.vehicle.state.speed > target_speed + 0.5 {
                    0.3
                } else {
                    0.
                },
                steering: (error * 2.).clamp(-1., 1.),
                handbrake: false,
                ..DrivingInput::default()
            },
            1. / 120.,
        );
        ground_metrics.observe(drive, tick >= 120);
        let movement = drive.vehicle.state.position.distance(last);
        travelled += movement;
        stuck = if movement < 0.00001 { stuck + 1 } else { 0 };
        last = drive.vehicle.state.position;
        if stuck > 600 {
            log.push_str(&format!(
                "FAIL stuck at waypoint {next}: {}\n",
                drive.telemetry()
            ));
            log.push_str(&ground_metrics.summary());
            std::fs::write(output, log)?;
            return Err("route controller stuck; see route log".into());
        }
    }
    log.push_str(&format!(
        "FAIL simulation limit; travelled_m={travelled:.2}; {}\n",
        drive.telemetry()
    ));
    log.push_str(&ground_metrics.summary());
    std::fs::write(output, log)?;
    Err("route drive exceeded simulation limit".into())
}

/// Diagnostic counters observed at every normal physics tick. They never feed
/// back into steering, streaming, physics, or the ground query selection.
#[derive(Default)]
struct GroundMetrics {
    ticks: u64,
    invalid_queries: u64,
    invalid_events: Vec<String>,
    missing_diagnostics: u64,
    airborne_after_settle: u64,
    minimum_grounded_after_settle: Option<usize>,
}
impl GroundMetrics {
    fn observe(&mut self, drive: &Drive, after_settle: bool) {
        self.ticks += 1;
        if let Some(wheels) = drive.vehicle.native_wheel_diagnostics() {
            for (index, wheel) in wheels.iter().enumerate() {
                if wheel.query_valid == Some(false) && self.invalid_events.len() < 16 {
                    self.invalid_events.push(format!("Invalid wheel query: tick={},position={:?},yaw={},wheel={},query_anchor={:?},grounded={},after_settle={}\n",self.ticks,drive.vehicle.state.position,drive.vehicle.state.yaw,index,wheel.query_anchor,wheel.grounded,after_settle));
                }
            }
            self.invalid_queries += wheels
                .iter()
                .filter(|w| w.query_valid == Some(false))
                .count() as u64;
            if after_settle {
                let grounded = wheels.iter().filter(|w| w.grounded).count();
                self.airborne_after_settle += u64::from(grounded == 0);
                self.minimum_grounded_after_settle = Some(
                    self.minimum_grounded_after_settle
                        .map_or(grounded, |v| v.min(grounded)),
                );
            }
        } else {
            self.missing_diagnostics += 1;
        }
    }
    fn summary(&self) -> String {
        format!("Per-tick ground diagnostics: ticks={},invalid_wheel_queries={},missing_diagnostic_ticks={},airborne_ticks_after_first_120={},minimum_grounded_after_first_120={:?}\n",self.ticks,self.invalid_queries,self.missing_diagnostics,self.airborne_after_settle,self.minimum_grounded_after_settle)+ &self.invalid_events.concat()
    }
}

fn horizontal(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0., v.z)
}

/// Project onto the nearby forward polyline, not a radius around several
/// waypoints. A car beside the inside of a turn must still follow its outer arc.
fn progress(points: &[(Vec3, u32)], position: Vec3, segment: usize, fraction: f32) -> (usize, f32) {
    let mut best = (segment, fraction);
    let mut distance = f32::INFINITY;
    let mut arc = 0.;
    for i in segment..(segment + 12).min(points.len() - 1) {
        let a = points[i].0;
        let b = points[i + 1].0;
        let direction = horizontal(b - a);
        let length = direction.length();
        let t = if length > 1e-5 {
            horizontal(position - a).dot(direction) / (length * length)
        } else {
            1.
        };
        let t = t.clamp(if i == segment { fraction } else { 0. }, 1.);
        let d = horizontal(position - a.lerp(b, t)).length_squared();
        if d < distance {
            distance = d;
            best = (i, t);
        }
        arc += length;
        if arc > 20. {
            break;
        }
    }
    best
}

fn lookahead(
    points: &[(Vec3, u32)],
    segment: usize,
    fraction: f32,
    mut remaining: f32,
) -> (Vec3, usize) {
    let mut from = points[segment].0.lerp(points[segment + 1].0, fraction);
    for (next, point) in points.iter().enumerate().skip(segment + 1) {
        let to = point.0;
        let distance = horizontal(to - from).length();
        if distance >= remaining && distance > 1e-5 {
            return (from.lerp(to, remaining / distance), next);
        }
        remaining -= distance;
        from = to;
    }
    (points.last().unwrap().0, points.len() - 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sector150_corner_lookahead_follows_road_arc_instead_of_skipping_inside_railing() {
        let points = [
            (1552.3164, -2229.2693),
            (1553.9672, -2232.8064),
            (1555.8229, -2232.8086),
            (1556.7358, -2235.6394),
            (1558.6246, -2235.6423),
            (1559.5459, -2232.8076),
            (1561.4098, -2232.801),
            (1563.0518, -2229.259),
            (1565.6615, -2228.555),
        ]
        .map(|(x, z)| (Vec3::new(x, 143.84, z), 150));
        let (i, t) = progress(&points, Vec3::new(1557.0288, 143.815, -2_232.059), 0, 0.);
        let (target, next) = lookahead(&points, i, t, 3.);
        assert!(next <= 4, "must follow the outside bend before the exit");
        assert!(
            target.z < -2234.,
            "lookahead should go around the railing, not through it: {target:?}"
        );
    }
    #[test]
    fn polyline_progress_cannot_reverse_when_vehicle_stops_short_of_a_segment() {
        let points = [(Vec3::ZERO, 1), (Vec3::X * 10., 2), (Vec3::X * 20., 3)];
        assert_eq!(progress(&points, Vec3::X * 2., 0, 0.5), (0, 0.5));
        assert_eq!(lookahead(&points, 0, 0.9, 3.), (Vec3::X * 12., 2));
    }
}
