//! InputPlayer pedal/direction arithmetic: 69cef0 then 69cd70.
//! `speed_value` is IVehicle.v90, not HUD-rounded speed. Its cache producer
//! is an explicit caller dependency; physical device action mapping is separate.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlayerPedals {
    pub throttle: f32,
    pub brake: f32,
    pub idle_brake_applied: bool,
}

impl crate::Vehicle {
    /// Recovered player pedal arithmetic with the current architecture's
    /// signed forward m/s supplied as a HOST speed adapter. The original
    /// IVehicle.v90 cache producer/units/cadence remain unresolved; this is
    /// not an assertion that its speed-dependent thresholds match exactly.
    /// Input uses raw positive throttle/brake action values. Native gear
    /// requests run before pedal swapping; direct Vehicle::step callers keep
    /// the existing explicit signed-throttle simulation input convention.
    pub fn prepare_player_input(&mut self, raw: crate::Input) -> crate::Input {
        let host_signed_forward_speed = self.state.speed;
        if self.native_handling.is_none() {
            // Preserve the unrelated legacy dynamics caller convention.
            let (throttle, brake) = if raw.throttle > 0. && host_signed_forward_speed < -0.1 {
                (0., raw.throttle)
            } else if raw.brake > 0. && raw.throttle == 0. && host_signed_forward_speed <= 0.1 {
                (-raw.brake, 0.)
            } else {
                (raw.throttle, raw.brake)
            };
            return crate::Input {
                throttle,
                brake,
                ..raw
            };
        }
        let current = if self.state.gear < 0 {
            0
        } else {
            (self.state.gear + 1) as usize
        };
        let target = direction_request(raw.throttle, raw.brake, host_signed_forward_speed, current);
        // Even the unchanged request registers this native packet convention.
        // The change routine returns without timers/side effects for same gear.
        self.request_native_gear(target.unwrap_or(current));
        let actual = if self.state.gear < 0 {
            0
        } else {
            (self.state.gear + 1) as usize
        };
        let pedals = player_pedals(raw.throttle, raw.brake, host_signed_forward_speed, actual);
        crate::Input {
            throttle: pedals.throttle,
            brake: pedals.brake,
            ..raw
        }
    }
}

/// 69cef0 requests a transmission change through virtual0c. A caller must
/// honor its acceptance before choosing the actual gear for pedal swapping.
pub fn direction_request(
    throttle: f32,
    brake: f32,
    speed_value: f32,
    gear: usize,
) -> Option<usize> {
    if gear == 0 {
        if speed_value > -5.0 && (brake == 0.0 || throttle > 0.0) {
            return Some(2);
        }
    } else if speed_value < 2.5 && brake > 0.0 && throttle == 0.0 {
        return Some(0);
    }
    None
}

/// 6a8870 initially writes the raw pedals, 69cef0 swaps them in reverse,
/// then 69cd70 may overwrite only braking when BOTH original pedals<=0.
pub fn player_pedals(throttle: f32, brake: f32, speed_value: f32, gear: usize) -> PlayerPedals {
    let (throttle_out, mut brake_out) = if gear == 0 {
        (brake, throttle)
    } else {
        (throttle, brake)
    };
    let mut idle_brake_applied = false;
    if throttle <= 0.0 && brake <= 0.0 && (gear == 0 || speed_value < 8.0) {
        let normalized = if gear == 0 {
            (-speed_value / 10.0).clamp(0.0, 1.0)
        } else {
            (speed_value / 8.0).clamp(0.0, 1.0)
        };
        brake_out = (1.0_f64 - normalized as f64 * 0.75) as f32;
        idle_brake_applied = true;
    }
    PlayerPedals {
        throttle: throttle_out,
        brake: brake_out,
        idle_brake_applied,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn direction_thresholds_are_strict_and_reverse_does_not_require_throttle() {
        assert_eq!(direction_request(0., 1., 2.5, 2), None);
        assert_eq!(direction_request(0., 1., 2.49, 2), Some(0));
        assert_eq!(direction_request(1., 1., 0., 2), None);
        assert_eq!(direction_request(1., 0., -5., 0), None);
        assert_eq!(direction_request(1., 0., -4.99, 0), Some(2));
        assert_eq!(direction_request(0., 0., 0., 0), Some(2));
        assert_eq!(direction_request(0., 1., 0., 0), None);
    }
    #[test]
    fn reverse_swaps_pedals_using_actual_not_requested_gear() {
        assert_eq!(player_pedals(0.2, 0.8, 0., 0).throttle, 0.8);
        assert_eq!(player_pedals(0.2, 0.8, 0., 0).brake, 0.2);
        assert_eq!(player_pedals(0., 1., 0., 2).brake, 1.);
    }
    #[test]
    fn idle_brake_has_original_forward_gate_and_reverse_asymmetry() {
        assert_eq!(player_pedals(0., 0., 0., 2).brake, 1.);
        assert_eq!(player_pedals(0., 0., 4., 2).brake, 0.625);
        assert!(!player_pedals(0., 0., 8., 2).idle_brake_applied);
        assert_eq!(player_pedals(0., 0., -5., 0).brake, 0.625);
        assert_eq!(player_pedals(0., 0., -20., 0).brake, 0.25);
        assert_eq!(player_pedals(0., 0., -1., 2).brake, 1.);
        assert!(!player_pedals(0.01, 0., 0., 2).idle_brake_applied);
        assert!(!player_pedals(0., 0.01, 0., 2).idle_brake_applied);
    }
}
