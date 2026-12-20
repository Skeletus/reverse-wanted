//! Pause navigation and the final, screen-space pass of the vehicle studio.
//! Input and drawing share a single layout in physical viewport coordinates.
use crate::hud::HudState;

pub mod lettering;
mod overlay;
mod panels;
pub(crate) use overlay::Overlay;

/// Vary the first shot on fast starts. Skip the dip at the cut itself.
pub fn loading_offset(seed: u64) -> f32 {
    (seed % crate::studio::SHOTS) as f32 * crate::studio::SHOT_SECONDS + 0.18
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Play,
    Garage,
    Progression,
    Settings,
}

const TABS: [Tab; 4] = [Tab::Play, Tab::Garage, Tab::Progression, Tab::Settings];

#[derive(Clone, Copy, Debug, Default)]
pub struct Career {
    pub total_bounty: u64,
    pub cash: i64,
    pub completed_goals: u32,
    pub goal_count: u32,
    pub objective: &'static str,
    pub strikes: u8,
}

#[derive(Clone, Copy)]
pub enum Screen<'a> {
    Pause(&'a Menu, &'a HudState),
    Loading {
        label: &'a str,
        done: usize,
        total: usize,
        time: f32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    PreviousTab,
    NextTab,
    Left,
    Right,
    Up,
    Down,
    Select,
    Back,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    None,
    Resume,
    Quit,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Menu {
    career: Option<Career>,
    player_name: Option<&'static str>,
    tab: Tab,
    hover: Option<Tab>,
    row: usize,
    confirm_quit: bool,
    gamepad: bool,
    hide_hud: bool,
    reduce_motion: bool,
    time: f32,
    tab_change: f32,
    tab_from: f32,
    focus_change: f32,
}

impl Menu {
    /// Reopening starts on Resume, retaining only the player's preferences
    /// and the current ledger snapshot, never a pending quit confirmation.
    pub fn open(&mut self) {
        *self = Self {
            career: self.career,
            player_name: self.player_name,
            hide_hud: self.hide_hud,
            reduce_motion: self.reduce_motion,
            gamepad: self.gamepad,
            ..Self::default()
        };
    }
    pub fn set_career(&mut self, career: Option<Career>) {
        self.career = career;
    }
    pub fn set_player_name(&mut self, name: &'static str) {
        self.player_name = Some(name);
    }
    pub fn tab(&self) -> Tab {
        self.tab
    }
    pub fn angle(&self) -> usize {
        if self.tab == Tab::Garage {
            self.row
        } else {
            0
        }
    }
    pub fn hud_visible(&self) -> bool {
        !self.hide_hud
    }
    pub fn motion(&self) -> bool {
        !self.reduce_motion
    }
    pub fn gamepad(&mut self, gamepad: bool) {
        self.gamepad = gamepad;
    }
    pub fn time(&self) -> f32 {
        self.time
    }
    pub fn tick(&mut self, dt: f32) {
        self.time += dt.max(0.);
    }

    fn ease(&self, since: f32, duration: f32) -> f32 {
        if !self.motion() {
            return 1.;
        }
        let x = ((self.time - since) / duration).clamp(0., 1.);
        1. - (1. - x).powi(3)
    }
    fn tab_position(&self) -> f32 {
        self.tab_from
            + (self.tab as usize as f32 - self.tab_from) * self.ease(self.tab_change, 0.22)
    }
    fn switch(&mut self, tab: Tab) {
        if self.tab != tab {
            self.tab_from = self.tab_position();
            self.tab = tab;
            self.tab_change = self.time;
            self.focus_change = self.time;
            self.row = 0;
        }
    }
    fn cycle_tab(&mut self, forward: bool) {
        self.switch(TABS[cycle(self.tab as usize, TABS.len(), forward)]);
    }
    fn focus(&mut self, row: usize) {
        if self.row != row {
            self.row = row;
            self.focus_change = self.time;
        }
    }
    fn row_count(&self) -> usize {
        match (self.tab, self.confirm_quit) {
            (_, true) | (Tab::Settings, _) => 2,
            (Tab::Progression, _) => 0,
            _ => 3,
        }
    }
    fn toggle(&mut self) {
        match self.row {
            0 => self.hide_hud = !self.hide_hud,
            _ => self.reduce_motion = !self.reduce_motion,
        }
    }
    fn quit_dialog(&mut self, open: bool) {
        self.confirm_quit = open;
        self.focus(if open { 0 } else { 2 });
    }

    pub fn action(&mut self, action: Action) -> Command {
        use Action::*;
        self.hover = None;
        let next = matches!(action, Right | Down | NextTab);
        match action {
            Back if self.confirm_quit => self.quit_dialog(false),
            Back => return Command::Resume,
            PreviousTab | NextTab => {
                if !self.confirm_quit {
                    self.cycle_tab(next);
                }
            }
            Left | Right if self.tab == Tab::Settings => self.toggle(),
            Left | Right | Up | Down if self.row_count() > 0 => {
                self.focus(cycle(self.row, self.row_count(), next));
            }
            Left | Right | Up | Down => self.cycle_tab(next),
            Select if self.confirm_quit => {
                if self.row == 1 {
                    return Command::Quit;
                }
                self.quit_dialog(false);
            }
            Select => match self.tab {
                Tab::Play => match self.row {
                    0 => return Command::Resume,
                    1 => self.switch(Tab::Settings),
                    _ => self.quit_dialog(true),
                },
                Tab::Garage => self.focus(cycle(self.row, 3, true)),
                Tab::Settings => self.toggle(),
                Tab::Progression => {}
            },
        }
        Command::None
    }

    /// Cursor positions and viewport size use winit physical pixels.
    pub fn pointer(&mut self, position: [f32; 2], viewport: [u32; 2], click: bool) -> Command {
        let l = Layout::new(viewport);
        let [x, y] = position.map(|v| v / l.scale);
        let hit = |[u, v, w, h]: Rect, skew: f32| {
            let start = u + skew * (0.5 - (y - v) / h);
            (start..start + w).contains(&x) && (v..v + h).contains(&y)
        };
        self.hover = None;
        if !self.confirm_quit {
            if let Some(t) = TABS.into_iter().find(|&t| hit(l.tab(t as usize), 6.)) {
                self.hover = Some(t);
                if click {
                    self.switch(t);
                }
                return Command::None;
            }
            for (right, action) in [(false, Action::PreviousTab), (true, Action::NextTab)] {
                if click && hit(l.shoulder(right), 6.) {
                    return self.action(action);
                }
            }
        }
        for i in 0..self.row_count() {
            if hit(l.card(self, i), 12.) {
                self.focus(i);
                if click && self.tab != Tab::Garage {
                    return self.action(Action::Select);
                }
                break;
            }
        }
        if click && hit(l.back(), 6.) {
            return self.action(Action::Back);
        }
        if click && self.tab != Tab::Progression && hit(l.select(), 6.) {
            return self.action(Action::Select);
        }
        Command::None
    }
}

fn cycle(index: usize, count: usize, forward: bool) -> usize {
    (index + if forward { 1 } else { count - 1 }) % count
}

// A 1920 x 1080 safe area, extended outwards on wide or tall displays.
type Rect = [f32; 4];
struct Layout {
    w: f32,
    h: f32,
    scale: f32,
}

impl Layout {
    const MARGIN: f32 = 92.;
    const TAB_WIDTH: f32 = 174.;
    fn new([width, height]: [u32; 2]) -> Self {
        let w = width.max(1) as f32;
        let h = height.max(1) as f32;
        let scale = (w / 1920.).min(h / 1080.);
        Self {
            w: w / scale,
            h: h / scale,
            scale,
        }
    }
    fn tab(&self, i: usize) -> Rect {
        [
            Self::MARGIN + 68. + Self::TAB_WIDTH * i as f32,
            62.,
            Self::TAB_WIDTH,
            48.,
        ]
    }
    fn shoulder(&self, right: bool) -> Rect {
        [
            if right {
                self.tab(TABS.len())[0] + 8.
            } else {
                Self::MARGIN
            },
            62.,
            60.,
            48.,
        ]
    }
    fn card(&self, m: &Menu, i: usize) -> Rect {
        if m.confirm_quit {
            return [
                self.w * 0.5 - 346. + i as f32 * 350.,
                self.h * 0.5 + 23.,
                342.,
                82.,
            ];
        }
        let y = self.h - 282.;
        match m.tab {
            Tab::Play => [Self::MARGIN + 478. * i as f32, y, 470., 106.],
            Tab::Garage => [Self::MARGIN + 180. * i as f32, y, 174., 106.],
            Tab::Settings => [
                self.w - Self::MARGIN - 550.,
                y - 94. + 94. * i as f32,
                550.,
                86.,
            ],
            Tab::Progression => unreachable!("progress is a read-only view"),
        }
    }
    fn back(&self) -> Rect {
        [Self::MARGIN, self.h - 103., 176., 48.]
    }
    fn select(&self) -> Rect {
        let [x, y, w, h] = self.back();
        [x + w + 5., y, 205., h]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Action::*;

    #[test]
    fn confirmation_is_modal_and_defaults_to_cancel() {
        let mut menu = Menu::default();
        for action in [Left, Select, NextTab, Select] {
            assert_eq!(menu.action(action), Command::None);
        }
        assert!(!menu.confirm_quit);
        assert_eq!(menu.tab(), Tab::Play);
        for action in [Select, Right, Back, Select, Right] {
            assert_eq!(menu.action(action), Command::None);
        }
        assert_eq!(menu.action(Select), Command::Quit);
        menu.open();
        assert_eq!(menu.action(Select), Command::Resume);
    }

    #[test]
    fn settings_persist_and_tab_animation_can_be_interrupted() {
        let mut m = Menu::default();
        m.action(Right);
        m.action(Select);
        assert_eq!(m.tab(), Tab::Settings);
        m.tick(0.04);
        let midpoint = m.tab_position();
        m.action(PreviousTab);
        assert_eq!(m.tab_position(), midpoint);
        m.action(NextTab);
        m.action(Select);
        m.action(Down);
        m.action(Select);
        assert_eq!(m.action(Back), Command::Resume);
        m.open();
        assert!(!m.hud_visible() && !m.motion());
        assert_eq!(m.tab(), Tab::Play);
    }

    #[test]
    fn scaled_mouse_targets_match_buttons_and_ignore_disabled_customization() {
        for size in [[1280, 720], [3440, 1440], [1024, 768]] {
            let l = Layout::new(size);
            let mut m = Menu::default();
            let click = |m: &mut Menu, [x, y, w, h]: Rect| {
                m.pointer(
                    [(x + w * 0.5) * l.scale, (y + h * 0.5) * l.scale],
                    size,
                    true,
                )
            };
            click(&mut m, l.tab(1));
            let rear = l.card(&m, 2);
            click(&mut m, rear);
            assert_eq!(m.angle(), 2);
            assert_eq!(
                click(&mut m, [l.w - 400., l.h - 260., 30., 30.]),
                Command::None
            );
            assert_eq!(m.angle(), 2);
            assert_eq!(click(&mut m, l.back()), Command::Resume);
        }
    }
}
