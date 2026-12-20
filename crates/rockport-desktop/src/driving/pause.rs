use super::{Button, Driver, Renderer};
use crate::InputState;
use nfsmw_render::{
    hud::HudState,
    menu::{Action, Command, Menu, Screen},
};
use winit::{
    event::{ElementState, MouseButton, WindowEvent},
    keyboard::{KeyCode, PhysicalKey},
};

#[derive(Default, PartialEq)]
enum Phase {
    #[default]
    Driving,
    Paused,
    Resuming,
}

#[derive(Default)]
pub(super) struct Pause {
    pub held: InputState,
    menu: Menu,
    hud: HudState,
    phase: Phase,
    fade: f32,
    cursor: Option<[f32; 2]>,
}

impl Pause {
    pub fn active(&self) -> bool {
        self.phase != Phase::Driving
    }
    pub fn opening(&self) -> bool {
        self.phase == Phase::Paused && self.fade == 0.
    }
    pub fn screen(&self) -> Screen<'_> {
        Screen::Pause(&self.menu, &self.hud)
    }
    pub fn button(&mut self, driver: &mut impl Driver, button: Button, pad: bool) -> Command {
        if self.phase == Phase::Resuming {
            return Command::None;
        }
        if !self.active() {
            if matches!(button, Button::Start) {
                driver.presentation_paused(true);
                self.held.clear();
                self.phase = Phase::Paused;
                self.hud = driver.hud_frame();
                self.menu.open();
                self.menu.set_career(driver.career());
                self.menu.set_player_name(driver.player_name());
                self.menu.gamepad(pad);
            }
            return Command::None;
        }
        self.menu.gamepad(pad);
        let command = match button {
            Button::Start => Command::Resume,
            Button::Navigate(action) => self.menu.action(action),
        };
        self.apply(command)
    }
    fn apply(&mut self, command: Command) -> Command {
        if command == Command::Resume {
            self.phase = Phase::Resuming;
        }
        command
    }
    pub fn input(
        &mut self,
        driver: &mut impl Driver,
        event: &WindowEvent,
        size: [u32; 2],
    ) -> Command {
        match event {
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = Some([position.x as f32, position.y as f32]);
            }
            WindowEvent::CursorLeft { .. } => self.cursor = None,
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {}
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Right,
                ..
            } => {
                return self.button(driver, Button::Navigate(Action::Back), false);
            }
            WindowEvent::KeyboardInput {
                event,
                is_synthetic,
                ..
            } if !event.repeat && (!is_synthetic || !event.state.is_pressed()) => {
                if let PhysicalKey::Code(code) = event.physical_key {
                    return self.key(driver, code, event.state.is_pressed());
                }
            }
            _ => return Command::None,
        }
        if self.phase == Phase::Paused {
            self.menu.gamepad(false);
            let click = matches!(event, WindowEvent::MouseInput { .. });
            let command = self
                .menu
                .pointer(self.cursor.unwrap_or([-1., -1.]), size, click);
            return self.apply(command);
        }
        Command::None
    }
    fn key(&mut self, driver: &mut impl Driver, code: KeyCode, pressed: bool) -> Command {
        use KeyCode::*;
        if !self.active() {
            if code == Escape && pressed {
                return self.button(driver, Button::Start, false);
            }
            self.held.key(code, pressed, false);
        } else if pressed {
            let action = match code {
                Escape | Backspace => Action::Back,
                KeyQ => Action::PreviousTab,
                KeyE => Action::NextTab,
                KeyA | ArrowLeft => Action::Left,
                KeyD | ArrowRight => Action::Right,
                KeyW | ArrowUp => Action::Up,
                KeyS | ArrowDown => Action::Down,
                Enter | NumpadEnter | Space => Action::Select,
                _ => return Command::None,
            };
            return self.button(driver, Button::Navigate(action), false);
        }
        Command::None
    }
    // The two render paths meet at black; keep the world frozen and audio
    // suspended on both sides of the transition, including a quick reversal.
    fn advance(&mut self, dt: f32) -> (bool, f32) {
        let dt = dt.clamp(0., 0.06);
        let delta = if self.menu.motion() { dt / 0.30 } else { 1. };
        self.menu.tick(dt);
        self.fade = if self.phase == Phase::Paused {
            (self.fade + delta).min(1.)
        } else {
            (self.fade - delta).max(0.)
        };
        let studio = self.fade > 0.4;
        let x = if studio {
            (self.fade - 0.4) / 0.6
        } else {
            1. - self.fade / 0.4
        };
        (studio, x * x * (3. - 2. * x))
    }
    pub fn render(
        &mut self,
        dt: f32,
        renderer: &mut Renderer,
        driver: &mut impl Driver,
    ) -> Result<(), wgpu::SurfaceError> {
        let (studio, opacity) = self.advance(dt);
        if studio {
            renderer.render_studio(self.screen(), opacity)?;
        } else {
            renderer.set_hud_visible(self.menu.hud_visible());
            renderer.render_with_fade(opacity)?;
        }
        self.presented(driver);
        Ok(())
    }

    fn presented(&mut self, driver: &mut impl Driver) {
        if self.phase == Phase::Resuming && self.fade == 0. {
            self.phase = Phase::Driving;
            driver.presentation_paused(false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nfsmw_render::{menu::Tab, DrivingFrame, DrivingInput};

    #[derive(Default)]
    struct Frozen(Vec<bool>);
    impl Driver for Frozen {
        fn step(&mut self, _: DrivingInput, _: f32) {
            panic!("fixed step while paused")
        }
        fn reset(&mut self) {
            panic!("reset while paused")
        }
        fn frame(&self) -> DrivingFrame {
            panic!("gameplay update while paused")
        }
        fn presentation_paused(&mut self, paused: bool) {
            self.0.push(paused);
        }
    }

    #[test]
    fn menu_keys_are_isolated_through_the_last_resume_frame() {
        let mut pause = Pause::default();
        let mut driver = Frozen::default();
        for key in [KeyCode::KeyW, KeyCode::KeyQ, KeyCode::Escape, KeyCode::KeyE] {
            pause.key(&mut driver, key, true);
        }
        assert!(pause.active());
        assert_eq!(pause.menu.tab(), Tab::Garage);
        for _ in 0..120 {
            let (_, opacity) = pause.advance(1. / 60.);
            assert!((0. ..=1.).contains(&opacity));
            pause.presented(&mut driver);
        }
        assert_eq!(pause.fade, 1.);
        assert_eq!(
            pause.key(&mut driver, KeyCode::Escape, true),
            Command::Resume
        );
        pause.key(&mut driver, KeyCode::Space, true);
        for _ in 0..30 {
            if !pause.active() {
                break;
            }
            pause.advance(1. / 60.);
            assert_eq!(driver.0, [true]);
            pause.presented(&mut driver);
        }
        assert!(!pause.active());
        assert_eq!(driver.0, [true, false]);
        let first = pause.held.driving(true);
        assert_eq!(first.throttle, 0.);
        assert_eq!(first.shift_delta, 0);
        assert!(!first.handbrake);
    }

    #[test]
    fn quick_gamepad_reversal_waits_for_a_successful_present() {
        let mut pause = Pause::default();
        let mut driver = Frozen::default();
        pause.button(&mut driver, Button::Start, true);
        pause.advance(0.04);
        pause.button(&mut driver, Button::Start, true);
        assert_eq!(pause.advance(0.05), (false, 1.));
        assert!(pause.active());
        pause.presented(&mut driver);
        assert_eq!(driver.0, [true, false]);
        assert!(!pause.active());
    }
}
