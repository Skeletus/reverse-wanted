//! Read-only physics-to-audio bridge. One producer, one audio consumer.
//! The callback takes one bounded snapshot attempt and retains its last complete
//! state if publication overlaps it; it never waits for the simulation thread.
use nfsmw_vehicle::Vehicle;
use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Clone, Copy, Debug, Default)]
pub struct WheelState {
    pub omega: f32,
    pub radius: f32,
    pub slip_velocity: f32,
    pub lateral_velocity: f32,
    pub longitudinal_velocity: f32,
    pub grip_ratio: f32,
    pub load: f32,
    pub slip_threshold: f32,
    pub grounded: bool,
    pub locked: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    pub rpm: f32,
    ///694160 ->Engine.v4=6a03a0 reads the existing Engine+180 filter.
    pub sound_rpm: f32,
    pub throttle: f32,
    pub gear: i32,
    pub speed: f32,
    pub velocity: [f32; 3],
    pub front_steering: [f32; 2],
    pub clutch_state: u32,
    pub clutch_remaining: f32,
    pub shift_remaining: f32,
    pub engine_torque: f32,
    pub wheels: [WheelState; 4],
    pub paused: bool,
    pub reset_serial: u32,
}

impl State {
    pub fn read(vehicle: &Vehicle, throttle: f32, paused: bool, reset_serial: u32) -> Self {
        let crank = vehicle.native_crank_diagnostics();
        Self {
            rpm: vehicle.state.engine_rpm,
            sound_rpm: vehicle
                .native_display_rpm()
                .unwrap_or(vehicle.state.engine_rpm),
            throttle,
            gear: vehicle.state.gear,
            speed: vehicle.state.speed,
            velocity: vehicle.state.velocity.to_array(),
            front_steering: vehicle.state.front_steering,
            clutch_state: crank.map_or(0, |c| c.clutch_state),
            clutch_remaining: crank.map_or(0., |c| c.clutch_remaining),
            shift_remaining: crank.map_or(0., |c| c.shift_remaining),
            engine_torque: vehicle
                .native_body_diagnostics()
                .map_or(0., |b| b.net_engine_torque_nm),
            wheels: vehicle.native_wheel_diagnostics().map_or(
                [WheelState::default(); 4],
                |wheels| {
                    wheels.map(|w| WheelState {
                        omega: w.omega_rad_s,
                        radius: w.radius_m,
                        slip_velocity: w.slip_velocity_mps,
                        lateral_velocity: w.lateral_velocity_mps,
                        longitudinal_velocity: w.last_longitudinal_velocity_mps,
                        grip_ratio: w.grip_ratio,
                        load: w.normal_load_n,
                        slip_threshold: w.slip_threshold_mps,
                        grounded: w.grounded,
                        locked: w.locked,
                    })
                },
            ),
            paused,
            reset_serial,
        }
    }

    fn encode(self) -> [u32; 56] {
        let mut data = [0; 56];
        data[..16].copy_from_slice(&[
            self.rpm.to_bits(),
            self.throttle.to_bits(),
            self.gear as u32,
            self.speed.to_bits(),
            self.clutch_state,
            self.clutch_remaining.to_bits(),
            self.shift_remaining.to_bits(),
            self.engine_torque.to_bits(),
            u32::from(self.paused),
            self.reset_serial,
            self.sound_rpm.to_bits(),
            self.velocity[0].to_bits(),
            self.velocity[1].to_bits(),
            self.velocity[2].to_bits(),
            self.front_steering[0].to_bits(),
            self.front_steering[1].to_bits(),
        ]);
        for (w, target) in self.wheels.into_iter().zip(data[16..].chunks_mut(10)) {
            target.copy_from_slice(&[
                w.omega.to_bits(),
                w.radius.to_bits(),
                w.slip_velocity.to_bits(),
                w.lateral_velocity.to_bits(),
                w.longitudinal_velocity.to_bits(),
                w.grip_ratio.to_bits(),
                w.load.to_bits(),
                w.slip_threshold.to_bits(),
                u32::from(w.grounded),
                u32::from(w.locked),
            ]);
        }
        data
    }

    fn decode(data: [u32; 56]) -> Self {
        Self {
            rpm: f32::from_bits(data[0]),
            throttle: f32::from_bits(data[1]),
            gear: data[2] as i32,
            speed: f32::from_bits(data[3]),
            clutch_state: data[4],
            clutch_remaining: f32::from_bits(data[5]),
            shift_remaining: f32::from_bits(data[6]),
            engine_torque: f32::from_bits(data[7]),
            paused: data[8] != 0,
            reset_serial: data[9],
            sound_rpm: f32::from_bits(data[10]),
            velocity: [
                f32::from_bits(data[11]),
                f32::from_bits(data[12]),
                f32::from_bits(data[13]),
            ],
            front_steering: [f32::from_bits(data[14]), f32::from_bits(data[15])],
            wheels: std::array::from_fn(|i| {
                let d = &data[16 + i * 10..];
                WheelState {
                    omega: f32::from_bits(d[0]),
                    radius: f32::from_bits(d[1]),
                    slip_velocity: f32::from_bits(d[2]),
                    lateral_velocity: f32::from_bits(d[3]),
                    longitudinal_velocity: f32::from_bits(d[4]),
                    grip_ratio: f32::from_bits(d[5]),
                    load: f32::from_bits(d[6]),
                    slip_threshold: f32::from_bits(d[7]),
                    grounded: d[8] != 0,
                    locked: d[9] != 0,
                }
            }),
        }
    }
}

pub struct Mailbox {
    sequence: AtomicU32,
    fields: [AtomicU32; 56],
}

impl Mailbox {
    pub fn new(initial: State) -> Self {
        Self {
            sequence: AtomicU32::new(0),
            fields: initial.encode().map(AtomicU32::new),
        }
    }
    /// Called only by the simulation owner. Sequentially consistent atomics
    /// give the version and its fields one shared order, including on ARM.
    pub fn publish(&self, value: State) {
        self.sequence.fetch_add(1, Ordering::SeqCst);
        for (field, value) in self.fields.iter().zip(value.encode()) {
            field.store(value, Ordering::SeqCst);
        }
        self.sequence.fetch_add(1, Ordering::SeqCst);
    }
    pub fn read(&self) -> Option<State> {
        let before = self.sequence.load(Ordering::SeqCst);
        if before & 1 != 0 {
            return None;
        }
        let fields = self.fields.each_ref().map(|v| v.load(Ordering::SeqCst));
        (before == self.sequence.load(Ordering::SeqCst)).then(|| State::decode(fields))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn concurrent_snapshots_do_not_mix_physics_ticks_or_lose_signed_gears() {
        let mailbox = std::sync::Arc::new(Mailbox::new(State::default()));
        let writer = mailbox.clone();
        let producer = std::thread::spawn(move || {
            for i in 1..10000 {
                let value = i as f32;
                writer.publish(State {
                    rpm: value,
                    throttle: value,
                    gear: -1,
                    wheels: [WheelState {
                        omega: value,
                        load: value,
                        ..Default::default()
                    }; 4],
                    ..Default::default()
                });
            }
        });
        for _ in 0..10000 {
            if let Some(s) = mailbox.read() {
                assert_eq!(s.rpm, s.throttle);
                for w in s.wheels {
                    assert_eq!(w.omega, s.rpm);
                    assert_eq!(w.load, s.rpm);
                }
                if s.rpm > 0. {
                    assert_eq!(s.gear, -1);
                }
            }
        }
        producer.join().unwrap();
        assert_eq!(mailbox.read().unwrap().rpm, 9999.);
    }
}
