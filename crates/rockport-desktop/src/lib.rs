//! Windows application shell. Simulation time belongs to the runtime session.
use std::{
    collections::{HashSet, VecDeque},
    sync::Arc,
    time::Instant,
};
use winit::{
    event::Event,
    event_loop::{EventLoop, EventLoopWindowTarget},
    keyboard::KeyCode,
    window::{Window, WindowBuilder},
};
pub fn run<F>(
    title: &str,
    build: impl FnOnce(Arc<Window>) -> Result<F, Box<dyn std::error::Error>>,
) -> Result<(), Box<dyn std::error::Error>>
where
    F: FnMut(Event<()>, &EventLoopWindowTarget<()>, &Arc<Window>) + 'static,
{
    let events = EventLoop::new()?;
    let window = Arc::new(
        WindowBuilder::new()
            .with_title(title)
            .with_inner_size(winit::dpi::LogicalSize::new(1440., 900.))
            .build(&events)?,
    );
    let mut handler = build(window.clone())?;
    events.run(move |event, target| handler(event, target, &window))?;
    Ok(())
}
pub struct FrameClock {
    last: Instant,
}
impl Default for FrameClock {
    fn default() -> Self {
        Self {
            last: Instant::now(),
        }
    }
}
impl FrameClock {
    pub fn reset(&mut self) {
        self.last = Instant::now();
    }
    pub fn elapsed(&mut self) -> f64 {
        let now = Instant::now();
        let delta = now.duration_since(self.last).as_secs_f64();
        self.last = now;
        delta
    }
}
#[derive(Default)]
pub struct InputState {
    held: HashSet<KeyCode>,
    shifts: VecDeque<i8>,
}
impl InputState {
    pub fn clear(&mut self) {
        self.held.clear();
        self.shifts.clear();
    }
    pub fn key(&mut self, key: KeyCode, pressed: bool, repeat: bool) {
        if pressed {
            if self.held.insert(key) && !repeat {
                match key {
                    KeyCode::KeyQ => self.shifts.push_back(-1),
                    KeyCode::KeyE => self.shifts.push_back(1),
                    _ => {}
                }
            }
        } else {
            self.held.remove(&key);
        }
    }
    pub fn held(&self, key: KeyCode) -> bool {
        self.held.contains(&key)
    }
    pub fn driving(&mut self, consume_shift: bool) -> nfsmw_render::DrivingInput {
        let active = |a, b| self.held.contains(&a) || self.held.contains(&b);
        let throttle = if active(KeyCode::KeyW, KeyCode::ArrowUp) {
            1.
        } else {
            0.
        };
        let brake = if active(KeyCode::KeyS, KeyCode::ArrowDown) {
            1.
        } else {
            0.
        };
        let steering = (if active(KeyCode::KeyA, KeyCode::ArrowLeft) {
            1.
        } else {
            0.
        }) - (if active(KeyCode::KeyD, KeyCode::ArrowRight) {
            1.
        } else {
            0.
        });
        nfsmw_render::DrivingInput {
            throttle,
            brake,
            steering,
            handbrake: self.held.contains(&KeyCode::Space),
            nitrous: self.held.contains(&KeyCode::ShiftLeft),
            look_side: i8::from(self.held.contains(&KeyCode::KeyJ))
                - i8::from(self.held.contains(&KeyCode::KeyL)),
            look_back: self.held.contains(&KeyCode::KeyK),
            shift_delta: if consume_shift {
                self.shifts.pop_front().unwrap_or(0)
            } else {
                0
            },
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn look_around_keys_are_independent_held_controls() {
        let mut input = InputState::default();
        input.key(KeyCode::KeyK, true, false);
        input.key(KeyCode::KeyJ, true, false);
        assert!(input.driving(true).look_back);
        assert_eq!(input.driving(true).look_side, 1);

        input.key(KeyCode::KeyL, true, false);
        assert_eq!(input.driving(true).look_side, 0);
        input.key(KeyCode::KeyJ, false, false);
        assert_eq!(input.driving(true).look_side, -1);
        input.key(KeyCode::KeyL, false, false);
        let centered = input.driving(true);
        assert!(centered.look_back);
        assert_eq!(centered.look_side, 0);

        input.clear();
        assert!(!input.driving(true).look_back);
    }

    #[test]
    fn repeat_and_focus_do_not_replay_actions() {
        let mut input = InputState::default();
        input.key(KeyCode::KeyE, true, false);
        input.key(KeyCode::KeyE, true, true);
        assert_eq!(input.driving(true).shift_delta, 1);
        assert_eq!(input.driving(true).shift_delta, 0);
        input.clear();
        assert_eq!(input.driving(true).throttle, 0.);
    }
}

pub mod driving;
