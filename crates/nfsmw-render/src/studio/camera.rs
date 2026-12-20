use super::{Car, Showroom, Uniform};
use crate::menu::{Screen, Tab};
use glam::{Mat4, Vec3, Vec4};
use std::f32::consts::TAU;

#[derive(Clone, Copy)]
struct Shot {
    // Spherical coordinates around the car keep even interrupted moves outside it.
    orbit: Vec3,
    // Height of the image plane at the car, then its centre in viewport UV.
    frame: Vec3,
    aim: Vec3,
    tint: Vec3,
    rig: u8,
}

fn shot(orbit: [f32; 3], frame: [f32; 3], tint: [f32; 3], rig: u8) -> Shot {
    Shot {
        orbit: orbit.into(),
        frame: frame.into(),
        aim: Vec3::Y * 0.68,
        tint: tint.into(),
        rig,
    }
}

impl Shot {
    fn blend(self, mut dest: Self, t: f32) -> Self {
        dest.orbit.x -= TAU * ((dest.orbit.x - self.orbit.x) / TAU).round();
        Self {
            orbit: self.orbit.lerp(dest.orbit, t),
            frame: self.frame.lerp(dest.frame, t),
            aim: self.aim.lerp(dest.aim, t),
            tint: self.tint.lerp(dest.tint, t),
            rig: if t < 0.5 { self.rig } else { dest.rig },
        }
    }
}

fn showroom(view: Showroom) -> Shot {
    use Showroom::*;
    let white = [0.75, 0.84, 1.0];
    let mut s = match view {
        Main => shot([-2.68, 0.057, 7.4], [4.04, 0.531, 0.445], white, 10),
        Settings => shot([-2.42, 0.064, 8.6], [6.72, 0.741, 0.547], white, 11),
        Inspect(view) => {
            // Use a separate rig identity at each stop so the director eases
            // from the current pose even when the player reverses mid-orbit.
            let stop = view % 8;
            let yaw = (stop as f32 - 3.) * TAU / 8.;
            let side = yaw.sin().abs();
            shot(
                [yaw, 0.085 + 0.052 * side, 8.5],
                [5.4 + 0.95 * side, 0.735, 0.535],
                white,
                23 + stop,
            )
        }
        Play(_) => shot(
            [1.57, 0.038, 10.1],
            [4.4, 0.50, 0.56],
            [0.67, 0.21, 0.044],
            12,
        ),
        Garage(_) => shot(
            [0.68, 0.123, 8.8],
            [4.85, 0.531, 0.552],
            [0.09, 0.39, 0.69],
            13,
        ),
        Blacklist(_) => shot(
            [-0.05, 0.077, 8.],
            [4.35, 0.49, 0.55],
            [0.70, 0.036, 0.062],
            14,
        ),
        Progression(_) => shot(
            [std::f32::consts::PI, 0.092, 7.8],
            [4.22, 0.5, 0.55],
            [0.58, 0.405, 0.042],
            15,
        ),
        Front => shot([-2.48, 0.115, 7.9], [5.9, 0.742, 0.555], white, 16),
        Side => shot([-1.56, 0.05, 9.4], [6.26, 0.74, 0.555], white, 17),
        Rear => shot([-0.56, 0.11, 7.4], [5.77, 0.695, 0.555], white, 18),
        Wheel => shot([-1.84, 0.076, 5.1], [1.92, 0.737, 0.614], white, 19),
        Paint => shot([-2.11, 0.314, 7.7], [6.14, 0.735, 0.553], white, 20),
        Spoiler => shot([-0.92, 0.263, 5.8], [2.73, 0.695, 0.513], white, 21),
        Hood => shot([-2.96, 0.708, 6.35], [3.71, 0.731, 0.573], white, 22),
        Loading => unreachable!("loading has its own camera sequence"),
    };
    s.aim = match view {
        Wheel => Vec3::new(-0.84, 0.35, -1.34),
        Spoiler => Vec3::new(0., 1.08, 1.85),
        Hood => Vec3::new(0., 0.89, -1.33),
        _ => s.aim,
    };
    s
}

fn pause(tab: Tab, angle: usize) -> Shot {
    match tab {
        Tab::Play => shot(
            [-1.64, 0.055, 9.1],
            [4.54, 0.525, 0.535],
            [0.62, 0.245, 0.052],
            4,
        ),
        Tab::Garage => {
            let blue = [0.14, 0.245, 0.38];
            match angle {
                0 => shot([0., 1.555, 8.], [4.7, 0.5, 0.79], blue, 5),
                1 => shot([-2.68, 0.17, 7.4], [4.55, 0.60, 0.474], blue, 6),
                _ => shot([0.59, 0.14, 7.35], [4.8, 0.395, 0.45], blue, 7),
            }
        }
        Tab::Progression => shot(
            [-0.68, 0.09, 7.8],
            [4.76, 0.651, 0.512],
            [0.46, 0.035, 0.032],
            8,
        ),
        Tab::Settings => shot(
            [2.19, 0.27, 8.2],
            [4.88, 0.345, 0.51],
            [0.47, 0.34, 0.077],
            9,
        ),
    }
}

// A cut on a light dip avoids flying the camera through the close-up shots.
// This clock only drives the presentation. It never controls loading.
fn loading(time: f32) -> (Shot, f32) {
    let phase = time / super::SHOT_SECONDS;
    let t = phase.fract();
    let white = [0.78, 0.84, 1.];
    let s = match phase as u64 % super::SHOTS {
        0 => shot(
            [1.51 + 0.23 * t, 0.04, 8.6],
            [4.38 - 0.42 * t, 0.50, 0.51],
            white,
            0,
        ),
        1 => shot(
            [-2.28 - 0.25 * t, 0.08, 8.1],
            [4.6 - 0.5 * t, 0.46, 0.51],
            [0.014, 0.135, 1.],
            1,
        ),
        2 => shot(
            [0.115 - 0.23 * t, 0.038, 5.9],
            [3.28 + 0.26 * t, 0.5, 0.53],
            [1., 0.012, 0.06],
            2,
        ),
        3 => shot(
            [2.54 + 0.23 * t, 0.23 - 0.17 * t, 6.8],
            [4.2, 0.58, 0.49],
            [1., 0.22, 0.018],
            3,
        ),
        4 => shot([0.49 - 0.22 * t, 0.075, 6.15], [3.6, 0.59, 0.49], white, 0),
        _ => shot([2.59 - 0.28 * t, 0.035, 7.1], [4.22, 0.6, 0.5], white, 0),
    };
    let gain = if phase < 0.5 {
        1.
    } else {
        (t.min(1. - t) * 16.).min(1.)
    };
    (s, gain)
}

#[derive(Default)]
pub(super) struct Director {
    last: Option<Shot>,
    from: Option<Shot>,
    changed: f32,
    time: f32,
    rig: u8,
    focus: Option<usize>,
    focus_time: f32,
}

impl Director {
    fn sample(&mut self, screen: Screen<'_>) -> (Shot, f32, f32, f32) {
        let menu = match screen {
            Screen::Loading { time, .. } => {
                self.last = None;
                let (s, gain) = loading(time);
                return (s, time, gain, 1.);
            }
            Screen::Pause(m, _) => m,
        };
        self.orbit(pause(menu.tab(), menu.angle()), menu.time(), menu.motion())
    }

    fn orbit(&mut self, mut dest: Shot, t: f32, motion: bool) -> (Shot, f32, f32, f32) {
        if motion {
            dest.orbit.x += 0.032 * (t * 0.39).sin();
            dest.orbit.y += 0.012 * (t * 0.46).sin();
            dest.frame.x += 0.065 * (t * 0.56).sin();
        }
        let first = self.last.is_none() || t < self.time;
        if first || self.rig != dest.rig {
            let mut start = dest;
            start.orbit.x -= 0.12;
            start.frame.x += 0.47;
            self.from = if first { Some(start) } else { self.last };
            self.changed = if first { 0. } else { t };
            self.rig = dest.rig;
        }
        self.time = t;
        let u = if motion {
            ((t - self.changed) / 0.65).clamp(0., 1.)
        } else {
            1.
        };
        let ease = u * u * (3. - 2. * u);
        let start = self.from.unwrap_or(dest);
        let panel = if start.rig == dest.rig {
            ease
        } else {
            (2. * ease - 1.).abs()
        };
        let state = start.blend(dest, ease);
        self.last = Some(state);
        (state, if motion { t } else { 0. }, 1., panel)
    }

    pub(super) fn uniform(
        &mut self,
        screen: Screen<'_>,
        car: &Car,
        size: [u32; 2],
        opacity: f32,
    ) -> Uniform {
        Self::project(self.sample(screen), car, size, opacity)
    }

    pub(super) fn showroom_uniform(
        &mut self,
        view: Showroom,
        t: f32,
        motion: bool,
        car: &Car,
        size: [u32; 2],
        opacity: f32,
    ) -> Uniform {
        use Showroom::*;
        let focus = match view {
            Play(i) | Garage(i) | Blacklist(i) | Progression(i) => Some(i),
            _ => None,
        };
        if self.focus != focus || t < self.time {
            self.focus = focus;
            self.focus_time = t;
        }
        let sample = if view == Loading {
            self.last = None;
            let time = if motion { t } else { 0. };
            let (shot, gain) = loading(time);
            (shot, time, gain, 1.)
        } else {
            self.orbit(showroom(view), t, motion)
        };
        let mut u = Self::project(sample, car, size, opacity);
        if let Some(index) = focus {
            let ease = if motion {
                1. - (1. - ((t - self.focus_time) / 0.24).clamp(0., 1.)).powi(3)
            } else {
                1.
            };
            let layer = (sample.0.rig as usize + index % 4) % 4;
            u.print = [
                layer as f32,
                (index % 2) as f32,
                (index / 2).min(2) as f32,
                ease * sample.3,
            ];
        }
        u
    }

    fn project(
        (s, time, gain, panel): (Shot, f32, f32, f32),
        car: &Car,
        size: [u32; 2],
        opacity: f32,
    ) -> Uniform {
        let [yaw, pitch, distance] = s.orbit.to_array();
        let (sy, cy) = yaw.sin_cos();
        let aim = s.aim;
        let eye = aim + Vec3::new(sy * pitch.cos(), pitch.sin(), cy * pitch.cos()) * distance;
        let aspect = size[0] as f32 / size[1] as f32;
        let [height, x, y] = s.frame.to_array();
        let span = height * (1.72 / aspect).max(1.);
        let projection =
            Mat4::perspective_rh(2. * (span / (2. * distance)).atan(), aspect, 0.06, 70.);
        let shift = Mat4::from_translation(Vec3::new(x * 2. - 1., 1. - 2. * y, 0.));
        let vp = shift * projection * Mat4::look_at_rh(eye, aim, Vec3::Y);
        let rig_yaw = match s.rig {
            0 if yaw > 1. && yaw < 2. => 1.63,
            1 => -2.41,
            2 => 0.,
            3 => 2.655,
            _ => yaw,
        };
        Uniform {
            vp: vp.to_cols_array_2d(),
            inverse: vp.inverse().to_cols_array_2d(),
            eye: eye.extend(time).to_array(),
            tint: s.tint.extend(s.rig as f32).to_array(),
            right: [rig_yaw.cos(), -rig_yaw.sin(), panel, gain],
            viewport: Vec4::new(
                size[0] as f32,
                size[1] as f32,
                opacity,
                if car.meshes.is_empty() { 0. } else { 1. },
            )
            .to_array(),
            offsets: [car.lift, car.sag, x, y],
            print: [0.; 4],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu::{Action, Menu};
    #[test]
    fn interrupted_orbits_stay_finite_and_continuous() {
        let mut d = Director::default();
        let mut menu = Menu::default();
        let h = Default::default();
        for i in 0..120 {
            let before = d.sample(Screen::Pause(&menu, &h)).0;
            if i % 3 == 0 {
                menu.action(Action::NextTab);
            }
            let after = d.sample(Screen::Pause(&menu, &h)).0;
            assert!((before.orbit - after.orbit).length() < 1e-5);
            assert!(after.orbit.z > 5.);
            menu.tick(0.06);
            let u = d.uniform(Screen::Pause(&menu, &h), &Car::default(), [800, 600], 1.);
            assert!(Mat4::from_cols_array_2d(&u.inverse).is_finite());
        }
    }
    #[test]
    fn loading_visits_all_rigs_on_its_own_clock() {
        assert_eq!([0., 3., 6., 9.].map(|t| loading(t).0.rig), [0, 1, 2, 3]);
    }

    #[test]
    fn focus_only_restarts_the_print_and_reduced_motion_keeps_the_light_on() {
        let mut director = Director::default();
        let car = Car::default();
        let mut sample =
            |view, t, motion| director.showroom_uniform(view, t, motion, &car, [1280, 720], 1.);
        sample(Showroom::Play(0), 0., true);
        let a = sample(Showroom::Play(0), 2., true);
        assert_eq!(a.print, [0., 0., 0., 1.]);
        let b = sample(Showroom::Play(1), 2., true);
        assert_eq!(a.vp, b.vp);
        assert_eq!(b.print, [1., 1., 0., 0.]);
        let c = sample(Showroom::Play(1), 2.1, true);
        assert!(0. < c.print[3] && c.print[3] < 1.);
        let d = sample(Showroom::Garage(2), 2.1, false);
        assert_eq!(d.print, [3., 0., 1., 1.]);
        let e = sample(Showroom::Garage(2), 22.1, false);
        assert_eq!(d.vp, e.vp);
        assert_eq!(d.eye, e.eye);
    }

    #[test]
    fn component_framing_and_interrupted_moves_are_stable_across_aspect_ratios() {
        use Showroom::*;
        let car = Car::default();
        for size in [[1024, 768], [1920, 1080], [3440, 1440]] {
            let mut d = Director::default();
            let mut last = d.showroom_uniform(Main, 1., true, &car, size, 1.);
            for (i, view) in [
                Settings,
                Play(0),
                Blacklist(2),
                Progression(1),
                Wheel,
                Spoiler,
                Hood,
                Paint,
                Front,
                Side,
                Rear,
            ]
            .into_iter()
            .enumerate()
            {
                let t = 1. + i as f32 * 0.25;
                let start = d.showroom_uniform(view, t, true, &car, size, 1.);
                assert_eq!(start.vp, last.vp);
                last = d.showroom_uniform(view, t + 0.25, true, &car, size, 1.);
                assert!(Mat4::from_cols_array_2d(&last.inverse).is_finite());
            }
            for view in [Settings, Wheel, Spoiler, Hood, Paint, Front, Side, Rear] {
                let shot = d.showroom_uniform(view, 1., false, &car, size, 1.);
                let clip = Mat4::from_cols_array_2d(&shot.vp) * showroom(view).aim.extend(1.);
                let screen_x = clip.x / clip.w * 0.5 + 0.5;
                assert!((0.68..0.77).contains(&screen_x));
            }
        }
    }
}
