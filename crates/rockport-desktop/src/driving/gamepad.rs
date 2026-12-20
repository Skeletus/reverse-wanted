//! Share one input snapshot between menu navigation and the driving host.
use super::Button;
use nfsmw_render::{menu::Action, DrivingInput};
use std::time::{Duration, Instant};
use windows::Gaming::Input::{Gamepad, GamepadButtons as Key, GamepadReading, GamepadVibration};

#[derive(Default)]
pub struct Controller {
    pad: Option<Gamepad>,
    last_scan: Option<Instant>,
    held: Key,
    blocked: Key,
    axes: DrivingInput,
    deadzone: f32,
    response: f32,
    swap: bool,
    vibration: bool,
    motors: [u8; 2],
    last_speed: Option<f32>,
}

impl Controller {
    pub fn configure(&mut self, deadzone: f32, response: f32, swap: bool, vibration: bool) {
        self.deadzone = deadzone.clamp(0., 0.8);
        self.response = response.clamp(0.5, 2.);
        self.swap = swap;
        self.vibration = vibration;
        self.clear();
    }

    pub fn clear(&mut self) {
        self.blocked = self.held;
        self.axes = DrivingInput::default();
        self.last_speed = None;
        self.motors([0, 0]);
    }

    /// A B press consumed by the phone must not also open the nitrous valve.
    pub fn consume_back(&mut self) {
        self.blocked |= Key::B;
        self.axes.nitrous = false;
    }

    fn motors(&mut self, levels: [u8; 2]) {
        if self.motors != levels {
            if let Some(pad) = &self.pad {
                let _ = pad.SetVibration(GamepadVibration {
                    LeftMotor: f64::from(levels[0]) / 100.,
                    RightMotor: f64::from(levels[1]) / 100.,
                    ..Default::default()
                });
            }
            self.motors = levels;
        }
    }

    /// Reserve the low motor for a sharp loss of road speed and the high
    /// motor for sliding under handbrake. Never leave motors running in menus.
    pub fn rumble(&mut self, speed_kmh: f32, handbrake: bool) {
        if !self.vibration || self.pad.is_none() {
            return;
        }
        let speed = speed_kmh.abs();
        let drop = self.last_speed.replace(speed).unwrap_or(speed) - speed;
        let impact = if drop > 5. {
            (drop * 3.).min(85.) as u8
        } else {
            self.motors[0].saturating_sub(6)
        };
        let skid = if handbrake {
            speed.min(100.) as u8 / 3
        } else {
            0
        };
        self.motors([impact, skid]);
    }

    pub fn driving(&mut self, mut input: DrivingInput, consume_shift: bool) -> DrivingInput {
        input.throttle = input.throttle.max(self.axes.throttle);
        input.brake = input.brake.max(self.axes.brake);
        input.handbrake |= self.axes.handbrake;
        input.nitrous |= self.axes.nitrous;
        input.look_back |= self.axes.look_back;
        if input.steering == 0. {
            input.steering = self.axes.steering;
        }
        if input.look_side == 0 {
            input.look_side = self.axes.look_side;
        }
        if consume_shift && input.shift_delta == 0 {
            input.shift_delta = std::mem::take(&mut self.axes.shift_delta);
        }
        input
    }

    pub fn poll(&mut self, now: Instant) -> Option<Button> {
        if self
            .last_scan
            .is_none_or(|t| now.duration_since(t) >= Duration::from_secs(1))
        {
            self.last_scan = Some(now);
            let first = Gamepad::Gamepads().and_then(|list| list.GetAt(0)).ok();
            if first != self.pad {
                self.clear();
                self.pad = first;
                self.held = Key::None;
                self.blocked = Key::None;
            }
        }
        let Ok(reading) = self.pad.as_ref()?.GetCurrentReading() else {
            self.clear();
            return None;
        };
        self.action(reading)
    }

    fn action(&mut self, reading: GamepadReading) -> Option<Button> {
        let mut down = reading.Buttons;
        let x = reading.LeftThumbstickX;
        let y = reading.LeftThumbstickY;
        for (key, value) in [
            (Key::DPadLeft, -x),
            (Key::DPadRight, x),
            (Key::DPadDown, -y),
            (Key::DPadUp, y),
        ] {
            // Separate engagement and release thresholds suppress stick jitter.
            if value > if self.held.contains(key) { 0.35 } else { 0.65 } {
                down |= key;
            }
        }
        let pressed = down & !self.held;
        self.held = down;
        self.blocked = self.blocked & down;
        let down = down & !self.blocked;
        let horizontal = x as f32;
        let amount = ((horizontal.abs() - self.deadzone) / (1. - self.deadzone)).clamp(0., 1.);
        self.axes.steering = -horizontal.signum() * amount.powf(self.response.max(0.5));
        self.axes.throttle = reading.RightTrigger as f32;
        self.axes.brake = reading.LeftTrigger as f32;
        if self.swap {
            std::mem::swap(&mut self.axes.throttle, &mut self.axes.brake);
        }
        self.axes.handbrake = down.contains(Key::X);
        self.axes.nitrous = down.contains(Key::B);
        self.axes.look_back = reading.RightThumbstickY < -0.6 || down.contains(Key::Y);
        self.axes.look_side =
            i8::from(reading.RightThumbstickX < -0.6) - i8::from(reading.RightThumbstickX > 0.6);
        if pressed.contains(Key::RightShoulder) {
            self.axes.shift_delta = 1;
        } else if pressed.contains(Key::LeftShoulder) {
            self.axes.shift_delta = -1;
        }
        use Button::{Navigate, Start};
        [
            (Key::Menu, Start),
            (Key::B, Navigate(Action::Back)),
            (Key::LeftShoulder, Navigate(Action::PreviousTab)),
            (Key::RightShoulder, Navigate(Action::NextTab)),
            (Key::DPadUp, Navigate(Action::Up)),
            (Key::DPadDown, Navigate(Action::Down)),
            (Key::DPadLeft, Navigate(Action::Left)),
            (Key::DPadRight, Navigate(Action::Right)),
            (Key::A, Navigate(Action::Select)),
        ]
        .into_iter()
        .find_map(|(key, button)| pressed.contains(key).then_some(button))
    }
}

impl Drop for Controller {
    fn drop(&mut self) {
        self.clear();
    }
}

#[test]
fn pedals_deadzone_and_single_shift_share_one_reading() {
    let mut pad = Controller::default();
    pad.configure(0.2, 1., true, false);
    let read = GamepadReading {
        LeftTrigger: 0.8,
        RightTrigger: 0.3,
        LeftThumbstickX: 0.16,
        Buttons: Key::RightShoulder | Key::X | Key::B,
        ..Default::default()
    };
    pad.action(read);
    let first = pad.driving(DrivingInput::default(), false);
    assert_eq!(
        (
            first.throttle,
            first.brake,
            first.steering,
            first.shift_delta
        ),
        (0.8, 0.3, 0., 0)
    );
    assert!(first.handbrake);
    assert!(first.nitrous);
    assert_eq!(pad.driving(DrivingInput::default(), true).shift_delta, 1);
    pad.action(GamepadReading {
        LeftThumbstickX: 0.6,
        ..read
    });
    let next = pad.driving(DrivingInput::default(), true);
    assert!((next.steering + 0.5).abs() < 0.0001);
    assert_eq!(next.shift_delta, 0);
    pad.clear();
    assert!(!pad.driving(DrivingInput::default(), true).nitrous);
    assert_eq!(pad.driving(DrivingInput::default(), true).throttle, 0.);
}

#[test]
fn ending_a_call_requires_a_new_press_for_boost() {
    let mut pad = Controller::default();
    let sample = |buttons| GamepadReading {
        Buttons: buttons,
        RightTrigger: 1.,
        ..Default::default()
    };
    assert!(matches!(
        pad.action(sample(Key::B)),
        Some(Button::Navigate(Action::Back))
    ));
    pad.consume_back();
    for _ in 0..2 {
        let input = pad.driving(DrivingInput::default(), true);
        assert!(!input.nitrous);
        assert_eq!(input.throttle, 1.);
        pad.action(sample(Key::B));
    }
    pad.action(sample(Key::None));
    pad.action(sample(Key::B));
    assert!(pad.driving(DrivingInput::default(), true).nitrous);
}

#[test]
fn handbrake_never_selects_a_location() {
    let mut pad = Controller::default();
    let read = |buttons| GamepadReading {
        Buttons: buttons,
        ..Default::default()
    };
    assert!(matches!(
        pad.action(read(Key::A)),
        Some(Button::Navigate(Action::Select))
    ));
    assert!(!pad.driving(DrivingInput::default(), true).handbrake);
    assert!(pad.action(read(Key::X)).is_none());
    assert!(pad.driving(DrivingInput::default(), true).handbrake);
    pad.clear();
    pad.action(read(Key::X));
    assert!(!pad.driving(DrivingInput::default(), true).handbrake);
    pad.action(read(Key::None));
    pad.action(read(Key::X));
    assert!(pad.driving(DrivingInput::default(), true).handbrake);
}

#[test]
fn buttons_fire_once_and_stick_must_recenter() {
    let mut pad = Controller::default();
    let mut read = |buttons, x| {
        pad.action(GamepadReading {
            Buttons: buttons,
            LeftThumbstickX: x,
            ..Default::default()
        })
    };
    assert!(matches!(read(Key::Menu, 0.), Some(Button::Start)));
    assert!(read(Key::Menu, 0.).is_none());
    assert!(matches!(
        read(Key::None, 0.8),
        Some(Button::Navigate(Action::Right))
    ));
    assert!(read(Key::None, 0.45).is_none());
    assert!(read(Key::None, 0.75).is_none());
    assert!(read(Key::None, 0.).is_none());
    assert!(matches!(
        read(Key::None, 0.9),
        Some(Button::Navigate(Action::Right))
    ));
}
