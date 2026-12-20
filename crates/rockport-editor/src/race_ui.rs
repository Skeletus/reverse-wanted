//! Race Testing Grounds. Preview and Play use the same installed event IDs.
use super::*;
use egui::{Color32, Pos2, Rect, Stroke, Ui};
use rockport_runtime::racing::{
    self, Difficulty, Event as RaceEvent, Mode, Preview, Settings, Status, CARS,
};
use std::path::Path;

const LINE: Color32 = Color32::from_rgb(88, 213, 239);
const START: Color32 = Color32::from_rgb(114, 231, 167);
const FINISH: Color32 = Color32::from_rgb(255, 162, 99);
const MARKERS: [Color32; 4] = [
    Color32::WHITE,
    Color32::GOLD,
    Color32::LIGHT_RED,
    Color32::LIGHT_GREEN,
];
const MODES: [Mode; 6] = [
    Mode::Sprint,
    Mode::Circuit,
    Mode::Knockout,
    Mode::Speedtrap,
    Mode::Drag,
    Mode::Tollbooth,
];

enum Loaded {
    Catalog(Result<Vec<RaceEvent>>),
    Preview(String, Result<Preview>),
}

// Keep parsing off the render thread. At most one preview is computed at a
// time. Skip queued selections when the user is browsing the list quickly.
struct Reader {
    requests: mpsc::Sender<String>,
    replies: mpsc::Receiver<Loaded>,
}

impl Reader {
    fn start(root: PathBuf) -> Result<Self> {
        let (requests, receive) = mpsc::channel::<String>();
        let (send, replies) = mpsc::channel();
        std::thread::Builder::new()
            .name("rockport-race-preview".into())
            .spawn(move || {
                if send.send(Loaded::Catalog(racing::catalog(&root))).is_err() {
                    return;
                }
                while let Ok(first) = receive.recv() {
                    let id = receive.try_iter().last().unwrap_or(first);
                    let route = racing::preview(&root, &id);
                    if send.send(Loaded::Preview(id, route)).is_err() {
                        break;
                    }
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self { requests, replies })
    }
}

#[derive(Default)]
pub(super) struct RaceUi {
    reader: Option<Reader>,
    error: Option<String>,
    events: Vec<RaceEvent>,
    filter: Option<Mode>,
    search: String,
    initial: Option<String>,
    project: Option<(Uuid, u64)>,
    settings: Settings,
    selected: Option<usize>,
    reveal: bool,
    preview: Option<Result<Preview>>,
    focus: Option<usize>,
    pub(super) telemetry: bool,
    live: Option<Status>,
}

impl RaceUi {
    pub(super) fn new(initial: Option<String>) -> Self {
        Self {
            initial,
            ..Default::default()
        }
    }

    fn select(&mut self, index: usize) {
        let event = &self.events[index];
        self.selected = Some(index);
        self.settings.event.clone_from(&event.id);
        self.settings.traffic = event.traffic;
        self.settings.police = event.police;
        self.settings.rivals = event.cars();
        let count = if event.mode == Mode::Tollbooth {
            0
        } else {
            event.opponents.clamp(1, 3) as usize
        };
        rivals(&mut self.settings, count);
        self.preview = None;
        self.focus = None;
        if let Some(reader) = &self.reader {
            if reader.requests.send(event.id.clone()).is_err() {
                self.error = Some("Race preview worker stopped".into());
            }
        }
    }

    fn poll(&mut self, root: &Path, editor: &EditorDocument) -> Result<()> {
        if self.reader.is_none() {
            self.reader = Some(Reader::start(root.to_owned())?);
        }
        while let Some(reader) = &self.reader {
            match reader.replies.try_recv() {
                Ok(Loaded::Catalog(result)) => {
                    self.events = result?;
                    if self.events.is_empty() {
                        return Err("No supported events in the installed catalog".into());
                    }
                }
                Ok(Loaded::Preview(id, result)) if self.settings.event == id => {
                    self.preview = Some(result.and_then(|route| {
                        if route.points.len() < 2 || route.points.iter().any(|p| !p.is_finite()) {
                            return Err("The selected event has no usable route".into());
                        }
                        self.focus = Some(grid_index(&route));
                        Ok(route)
                    }));
                }
                Ok(_) => {} // This reply belongs to an older selection.
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    return Err("Race preview worker stopped".into())
                }
            }
        }
        let project = &editor.document().project;
        let key = (project.id, editor.revision);
        if !self.events.is_empty() && self.project != Some(key) {
            self.project = Some(key);
            let saved = project
                .extra
                .get(racing::FIELD)
                .map(|value| serde_json::from_value::<Settings>(value.clone()))
                .transpose();
            self.filter = None;
            self.search.clear();
            self.settings = Settings::default();
            let saved = match saved {
                Ok(saved) => saved,
                Err(error) => {
                    self.selected = None;
                    self.preview = Some(Err(format!("Could not read saved settings ({error}). Select an event to start a new setup.")));
                    return Ok(());
                }
            };
            let id = self
                .initial
                .take()
                .or_else(|| saved.as_ref().map(|s| s.event.clone()))
                .unwrap_or_default();
            let index = if id.is_empty() {
                Some(
                    self.events
                        .iter()
                        .position(|event| {
                            event.id.eq_ignore_ascii_case("race_bin_15/15_2_1_sprint")
                        })
                        .unwrap_or(0),
                )
            } else {
                self.events
                    .iter()
                    .position(|event| event.id.eq_ignore_ascii_case(&id))
            };
            if let Some(index) = index {
                self.select(index);
                self.reveal = true;
                if let Some(saved) = saved {
                    self.settings = saved;
                    self.settings.event.clone_from(&self.events[index].id);
                    let count = if self.events[index].mode == Mode::Tollbooth {
                        0
                    } else {
                        self.settings.rivals.len().clamp(1, 3)
                    };
                    rivals(&mut self.settings, count);
                }
            } else {
                self.selected = None;
                self.preview = Some(Err(format!(
                    "Event {id} is unavailable. Select an installed event."
                )));
            }
        }
        Ok(())
    }

    pub(super) fn ready(&self) -> bool {
        self.error.is_none() && self.selected.is_some() && matches!(self.preview, Some(Ok(_)))
    }

    pub(super) fn apply(&self, document: &mut Document) -> Result<()> {
        if !self.ready() {
            return Err("Select an event with a loaded route".into());
        }
        let mut settings = self.settings.clone();
        if self
            .selected
            .is_some_and(|index| self.events[index].mode == Mode::Drag)
        {
            settings.automatic = false;
        }
        document
            .project
            .extra
            .insert(racing::FIELD.into(), json!(settings));
        Ok(())
    }

    fn browser(&mut self, ui: &mut Ui) {
        ui.heading("Events");
        let previous = self.filter;
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.filter, None, "All");
            for mode in MODES {
                ui.selectable_value(&mut self.filter, Some(mode), mode.label());
            }
        });
        ui.add(egui::TextEdit::singleline(&mut self.search).hint_text("Find a name or event ID"));
        let query = self.search.trim().to_lowercase();
        let rows: Vec<_> = self
            .events
            .iter()
            .enumerate()
            .filter(|(_, event)| {
                self.filter.is_none_or(|m| m == event.mode)
                    && (query.is_empty()
                        || event.id.to_lowercase().contains(&query)
                        || event.name.to_lowercase().contains(&query))
            })
            .map(|(index, _)| index)
            .collect();
        if previous != self.filter {
            if self.selected.is_none_or(|index| !rows.contains(&index)) {
                if let Some(&index) = rows.first() {
                    self.select(index);
                }
            }
            self.reveal = true;
        }
        ui.small(format!("{} of {} events", rows.len(), self.events.len()));
        ui.separator();
        let mut select = None;
        let mut area = egui::ScrollArea::vertical().auto_shrink([false, false]);
        if std::mem::take(&mut self.reveal) {
            if let Some(row) = rows.iter().position(|&index| Some(index) == self.selected) {
                area = area.vertical_scroll_offset(
                    row.saturating_sub(2) as f32 * (38. + ui.spacing().item_spacing.y),
                );
            }
        }
        area.show_rows(ui, 38., rows.len(), |ui, range| {
            for &index in &rows[range] {
                let e = &self.events[index];
                let title = if e.name.is_empty() { &e.id } else { &e.name };
                let (rect, response) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 38.),
                    egui::Sense::click(),
                );
                let selected = self.selected == Some(index);
                let visuals = ui.style().interact_selectable(&response, selected);
                let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
                if selected || response.hovered() {
                    painter.rect_filled(rect, 3., visuals.weak_bg_fill);
                }
                painter.text(
                    rect.left_top() + egui::vec2(6., 2.),
                    egui::Align2::LEFT_TOP,
                    title,
                    egui::FontId::proportional(14.),
                    visuals.text_color(),
                );
                let summary = match e.mode {
                    Mode::Tollbooth => "Tollbooth  ·  Solo".to_owned(),
                    Mode::Circuit | Mode::Knockout => format!(
                        "{}  ·  {} {}",
                        e.mode.label(),
                        e.laps,
                        if e.laps == 1 { "lap" } else { "laps" }
                    ),
                    _ => format!(
                        "{}  ·  {} {}",
                        e.mode.label(),
                        e.opponents,
                        if e.opponents == 1 { "rival" } else { "rivals" }
                    ),
                };
                painter.text(
                    rect.left_bottom() + egui::vec2(6., -2.),
                    egui::Align2::LEFT_BOTTOM,
                    summary,
                    egui::FontId::proportional(11.),
                    LINE,
                );
                if response
                    .on_hover_text(format!("{title}\n{}", e.id))
                    .clicked()
                {
                    select = Some(index);
                }
            }
        });
        if let Some(index) = select {
            self.select(index);
        }
    }

    fn setup(&mut self, ui: &mut Ui) {
        let Some(index) = self.selected else {
            if let Some(Err(error)) = &self.preview {
                ui.colored_label(Color32::LIGHT_RED, error);
            }
            return;
        };
        let event = &self.events[index];
        ui.heading(if event.name.is_empty() {
            &event.id
        } else {
            &event.name
        });
        ui.small(&event.id);
        ui.label(format!(
            "{}  ·  {} checkpoints",
            event.mode.label(),
            event.checkpoints
        ));
        ui.small(match event.mode {
            Mode::Sprint => "Pass each gate and reach the finish first.",
            Mode::Circuit => "Lead the field at the end of the final lap.",
            Mode::Knockout => "The last car on each lap is eliminated.",
            Mode::Speedtrap => "Build the highest total speed at the cameras.",
            Mode::Drag => {
                "Tap A or D to change lanes. Shift with Q and E before the engine overheats."
            }
            Mode::Tollbooth => "Race the clock. Collect time bonuses at the tollbooths.",
        });
        match &self.preview {
            None => {
                ui.spinner();
                ui.label("Building route…");
            }
            Some(Err(error)) => {
                ui.colored_label(Color32::LIGHT_RED, error);
            }
            Some(Ok(route)) => {
                if let Some(index) = route_map(ui, route, None) {
                    self.focus = Some(index);
                }
                let distance: f32 = route.points.windows(2).map(|p| p[0].distance(p[1])).sum();
                let laps = if event.mode == Mode::Knockout {
                    self.settings.rivals.len()
                } else {
                    usize::from(event.laps.max(1))
                };
                ui.label(format!(
                    "{:.2} km  ×  {} {}",
                    distance / 1000.,
                    laps,
                    if laps == 1 { "lap" } else { "laps" }
                ));
                ui.horizontal(|ui| {
                    if ui
                        .button(egui::RichText::new("View start").color(START))
                        .clicked()
                    {
                        self.focus = Some(grid_index(route));
                    }
                    if ui
                        .button(egui::RichText::new("View finish").color(FINISH))
                        .clicked()
                    {
                        self.focus = Some(route.points.len() - 1);
                    }
                });
                if !route.cameras.is_empty() || !route.bonuses.is_empty() {
                    ui.horizontal_wrapped(|ui| {
                        if !route.cameras.is_empty() {
                            ui.colored_label(
                                Color32::GOLD,
                                format!("{} cameras", route.cameras.len()),
                            );
                        }
                        if !route.bonuses.is_empty() {
                            ui.colored_label(
                                Color32::LIGHT_GREEN,
                                format!("{} bonuses", route.bonuses.len()),
                            );
                        }
                    });
                }
                ui.small("Hover for gate numbers. Click to inspect a turn.");
                if route.fallback_legs > 0 {
                    let count = route.fallback_legs;
                    let noun = if count == 1 { "leg" } else { "legs" };
                    ui.colored_label(
                        Color32::GOLD,
                        format!("{count} {noun} used an unrestricted road search."),
                    );
                }
            }
        }
        ui.separator();
        let s = &mut self.settings;
        if event.mode != Mode::Tollbooth {
            ui.horizontal(|ui| {
                ui.strong("Rivals");
                let mut count = s.rivals.len();
                for n in 1..=3 {
                    ui.selectable_value(&mut count, n, n.to_string());
                }
                if count != s.rivals.len() {
                    rivals(s, count);
                }
                if ui.small_button("Reset grid").clicked() {
                    s.rivals = event.cars();
                }
            });
            for (i, car) in s.rivals.iter_mut().enumerate() {
                let selector = egui::ComboBox::from_id_source(("race_car", i))
                    .width(ui.available_width())
                    .selected_text(format!("{}   {}", i + 1, car))
                    .show_ui(ui, |ui| {
                        for &name in CARS {
                            if ui.selectable_label(car == name, name).clicked() {
                                *car = name.to_owned();
                            }
                        }
                    });
                let source = event.presets.get(i).and_then(Option::as_deref);
                selector.response.on_hover_text(match source {
                    Some(id) if CARS.contains(&id) => format!("Installed event model · {id}"),
                    Some(id) => format!("The installed event specifies {id}. Choose a supported stock car for this slot."),
                    None => "No matched event model. This slot uses a suggested stock car.".to_owned(),
                });
            }
            ui.small("Driver difficulty");
            ui.horizontal(|ui| {
                for level in [Difficulty::Easy, Difficulty::Normal, Difficulty::Hard] {
                    ui.selectable_value(&mut s.difficulty, level, format!("{level:?}"));
                }
            });
        } else {
            ui.label("Solo time trial");
        }
        ui.horizontal(|ui| {
            ui.checkbox(&mut s.traffic, "Traffic");
            ui.checkbox(&mut s.police, "Police");
        });
        if event.mode != Mode::Drag {
            ui.checkbox(&mut s.automatic, "Automatic transmission");
        }
        ui.checkbox(&mut s.debug, "Start with AI telemetry");
    }
}

fn rivals(settings: &mut Settings, count: usize) {
    let cars = &mut settings.rivals;
    cars.truncate(count);
    while cars.len() < count {
        cars.push(CARS[cars.len() % CARS.len()].to_owned());
    }
}

impl App {
    pub(super) fn race_panels(&mut self, ctx: &egui::Context, playing: bool) {
        self.race.live = None;
        if let Some(session) = &self.session {
            if self.race.telemetry {
                self.race.live = session.race_status();
                if let Some(live) = &self.race.live {
                    egui::SidePanel::left("race_telemetry")
                        .default_width(285.)
                        .show(ctx, |ui| {
                            ui.heading("Race telemetry");
                            ui.label(format!("{}   ·   {:.2} s", live.phase, live.elapsed));
                            ui.horizontal_wrapped(|ui| {
                                ui.small(format!(
                                    "Civilian vehicles {}",
                                    session.traffic_population().active
                                ));
                                if let Some(police) = session.ambient_police_status() {
                                    ui.small(format!("Police · {:?}", police.phase));
                                    if police.player_damage > 0. {
                                        ui.small(format!(
                                            "Damage {:.0}%",
                                            police.player_damage * 100.
                                        ));
                                    }
                                }
                            });
                            if let Some(Ok(route)) = &self.race.preview {
                                route_map(ui, route, Some(live));
                            }
                            telemetry(ui, live);
                        });
                }
            }
            return;
        }
        if playing {
            return;
        }
        if self.race.error.is_none() {
            if let Err(error) = self.race.poll(&self.root, &self.editor) {
                self.message(&error);
                self.race.error = Some(error);
            }
        }
        egui::TopBottomPanel::bottom("race_tips").show(ctx, |ui| {
            ui.small("Right-drag to look   ·   WASD to fly or drive   ·   Q / E to shift   ·   Space for handbrake");
            if let Some(message) = self.messages.last() {
                ui.label(message);
            }
        });
        egui::SidePanel::left("race_browser")
            .default_width(268.)
            .min_width(190.)
            .show(ctx, |ui| {
                if let Some(message) = &self.race.error {
                    ui.colored_label(Color32::LIGHT_RED, message);
                    if ui.button("Reload events").clicked() {
                        self.race = RaceUi::new(None);
                    }
                } else if self.race.events.is_empty() {
                    ui.spinner();
                    ui.label("Reading events…");
                } else {
                    self.race.browser(ui);
                }
            });
        if self.race.error.is_some() || self.race.events.is_empty() {
            return;
        }
        egui::SidePanel::right("race_setup").default_width(278.).min_width(215.).show(ctx, |ui| {
            ui.add_enabled_ui(self.race.ready() && self.loading_edit_scene.is_none(), |ui| {
                if ui.add_sized([ui.available_width(), 34.],
                    egui::Button::new(egui::RichText::new("▶  Start race").strong().color(Color32::BLACK)).fill(START)
                ).clicked() {
                    self.action = Some(Action::Play);
                }
                if ui.button("Store setup in project")
                    .on_hover_text("Keep these settings with the scene. Use Save All to write the project.")
                    .clicked() {
                    if let Err(error) = self.editor.edit("Set race configuration", |doc| self.race.apply(doc)) {
                        self.message(error);
                    }
                }
            });
            ui.separator();
            egui::ScrollArea::vertical().show(ui, |ui| self.race.setup(ui));
        });
        if let (Some(index), Some(Ok(route))) = (self.race.focus.take(), &self.race.preview) {
            let (eye, yaw, pitch) = camera(&route.points, index);
            self.eye = eye;
            self.yaw = yaw;
            self.pitch = pitch;
        }
        self.race.telemetry = self.race.settings.debug;
    }

    pub(super) fn paint_race_route(&self, ui: &Ui, matrix: Mat4) {
        let Some(Ok(route)) = &self.race.preview else {
            return;
        };
        let mut overlay = self.rect;
        if self.race.live.is_some() {
            // Leave the race clock, minimap, pursuit strip and tachometer clear.
            overlay.set_top(self.rect.top() + self.rect.height() * 0.19);
            overlay.set_bottom(self.rect.bottom() - self.rect.height() * 0.36);
        }
        let painter = ui.painter().with_clip_rect(overlay);
        let segment = |a: Vec3, b: Vec3| {
            navigation_overlay::segment(matrix, self.rect, a.to_array(), b.to_array())
        };
        // In Play, a distant leg projected through a building can look like
        // the next turn. The overview map still shows the whole course.
        let player = self.race.live.as_ref().and_then(|s| s.participants.first());
        let mut spacing = 0.;
        for pair in route.points.windows(2) {
            if player.is_some_and(|car| car.position.distance_squared(pair[0]) > 180. * 180.) {
                continue;
            }
            let (a, b) = (pair[0] + Vec3::Y * 0.35, pair[1] + Vec3::Y * 0.35);
            if let Some([from, to]) = segment(a, b) {
                painter.line_segment([from, to], Stroke::new(2_f32, LINE));
                spacing += from.distance(to);
                if spacing > 55. && from.distance(to) > 2. {
                    arrow(&painter, from, to);
                    spacing = 0.;
                }
            }
        }
        for (point, marker) in markers(route) {
            if player.is_some() && matches!(marker, Marker::Start) {
                continue;
            }
            let clip = matrix * point.extend(1.);
            if clip.w < 0. || clip.w > 300. || !(0. ..=clip.w).contains(&clip.z) {
                continue;
            }
            if let Some(screen) = self.project_point(matrix, point + Vec3::Y * 2.) {
                let color = marker.color();
                painter.circle_filled(screen, 4., color);
                painter.text(
                    screen - egui::vec2(0., 6.),
                    egui::Align2::CENTER_BOTTOM,
                    marker.name(),
                    egui::FontId::monospace(13.),
                    color,
                );
            }
        }
        if let Some(status) = self.race.live.as_ref().filter(|status| status.elapsed > 0.) {
            for (i, car) in status.participants.iter().enumerate().skip(1) {
                let color = MARKERS[i % MARKERS.len()];
                if self
                    .project_point(matrix, car.position + Vec3::Y)
                    .is_none_or(|screen| !self.rect.contains(screen))
                {
                    continue;
                }
                if let Some(ray) = segment(car.position + Vec3::Y, car.target + Vec3::Y * 0.35) {
                    painter.line_segment(ray, Stroke::new(2_f32, color));
                    painter.circle_stroke(ray[1], 5., Stroke::new(2_f32, color));
                }
            }
        }
    }
}

// On circuits the polyline begins at the timing line. The starting grid
// can be farther along the road.
fn grid_index(route: &Preview) -> usize {
    route
        .points
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            a.distance_squared(route.start)
                .total_cmp(&b.distance_squared(route.start))
        })
        .map_or(0, |(i, _)| i)
}

fn camera(route: &[Vec3], index: usize) -> (Vec3, f32, f32) {
    let point = route[index];
    let look = route[index + 1..]
        .iter()
        .map(|p| *p - point)
        .chain(route[..index].iter().rev().map(|p| point - *p))
        .map(|delta| Vec3::new(delta.x, 0., delta.z))
        .find(|flat| flat.length() > 2.)
        .unwrap_or(Vec3::NEG_Z)
        .normalize();
    (
        point - look * 34. + Vec3::Y * 26.,
        look.x.atan2(-look.z),
        -0.55,
    )
}

fn arrow(painter: &egui::Painter, from: Pos2, to: Pos2) {
    let center = from.lerp(to, 0.5);
    let d = (to - from).normalized();
    let cross = d.rot90() * 4.;
    for end in [center - d * 6. + cross, center - d * 6. - cross] {
        painter.line_segment([end, center], Stroke::new(2_f32, Color32::WHITE));
    }
}

fn map_projection(points: &[Vec3], rect: Rect) -> impl Fn(Vec3) -> Pos2 {
    let (mut lo, mut hi) = (points[0], points[0]);
    for &p in points {
        lo = lo.min(p);
        hi = hi.max(p);
    }
    let span = (hi - lo).max(Vec3::ONE);
    let scale = (rect.width() / span.x).min(rect.height() / span.z);
    let center = (hi + lo) * 0.5;
    move |p| rect.center() + egui::vec2(p.x - center.x, p.z - center.z) * scale
}

#[derive(Clone, Copy)]
enum Marker {
    Start,
    Finish,
    Gate(usize),
    Camera(usize),
    Bonus(usize),
}

impl Marker {
    fn color(self) -> Color32 {
        match self {
            Self::Start => START,
            Self::Finish => FINISH,
            Self::Gate(_) => Color32::WHITE,
            Self::Camera(_) => Color32::GOLD,
            Self::Bonus(_) => Color32::LIGHT_GREEN,
        }
    }

    fn name(self) -> String {
        match self {
            Self::Start => "Start".into(),
            Self::Finish => "Finish".into(),
            Self::Gate(i) => format!("Gate {i}"),
            Self::Camera(i) => format!("Camera {i}"),
            Self::Bonus(i) => format!("Bonus {i}"),
        }
    }
}

fn markers(route: &Preview) -> impl Iterator<Item = (Vec3, Marker)> + '_ {
    fn numbered(
        points: &[Vec3],
        kind: fn(usize) -> Marker,
    ) -> impl Iterator<Item = (Vec3, Marker)> + '_ {
        points
            .iter()
            .enumerate()
            .map(move |(i, &point)| (point, kind(i + 1)))
    }
    numbered(&route.checkpoints, Marker::Gate)
        .chain(numbered(&route.cameras, Marker::Camera))
        .chain(numbered(&route.bonuses, Marker::Bonus))
        .chain([(route.finish, Marker::Finish), (route.start, Marker::Start)])
}

// At the start of a long course several cars fit inside a single map pixel.
// Keep each rank readable and connect displaced labels to their true position.
fn rank_position(point: Pos2, rect: Rect, occupied: &[Pos2]) -> Pos2 {
    let offsets = [
        (0., 0.),
        (1., 0.),
        (-1., 0.),
        (0., 1.),
        (0., -1.),
        (1., 1.),
        (-1., 1.),
        (1., -1.),
        (-1., -1.),
    ];
    offsets
        .into_iter()
        .map(|(x, y)| point + egui::vec2(x, y) * 21.)
        .find(|p| {
            rect.shrink(8.).contains(*p) && occupied.iter().all(|q| q.distance_sq(*p) >= 16. * 16.)
        })
        .unwrap_or(point)
}

fn route_map(ui: &mut Ui, route: &Preview, status: Option<&Status>) -> Option<usize> {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), 166.),
        if status.is_some() {
            egui::Sense::hover()
        } else {
            egui::Sense::click()
        },
    );
    let painter = ui.painter().with_clip_rect(ui.clip_rect().intersect(rect));
    painter.rect_filled(rect, 5., Color32::from_rgb(12, 19, 28));
    let project = map_projection(&route.points, rect.shrink(14.));
    let mut spacing = 0.;
    for pair in route.points.windows(2) {
        let (a, b) = (project(pair[0]), project(pair[1]));
        painter.line_segment([a, b], Stroke::new(2.5_f32, LINE));
        spacing += a.distance(b);
        if spacing > 65. && a.distance(b) > 0.25 {
            arrow(&painter, a, b);
            spacing = 0.;
        }
    }
    let mut hover = None;
    for (point, marker) in markers(route) {
        let p = project(point);
        let radius = match marker {
            Marker::Finish => 6.,
            Marker::Gate(_) => 2.5,
            _ => 4.,
        };
        painter.circle_filled(p, radius + 0.8, Color32::BLACK);
        painter.circle_filled(p, radius, marker.color());
        if response
            .hover_pos()
            .is_some_and(|cursor| cursor.distance(p) <= 8.)
        {
            hover = Some(marker);
        }
    }
    if let Some(status) = status {
        let mut labels = Vec::with_capacity(status.participants.len());
        for (index, car) in status.participants.iter().enumerate() {
            let point = project(car.position);
            let position = rank_position(point, rect, &labels);
            labels.push(position);
            painter.line_segment(
                [point, position],
                Stroke::new(1_f32, MARKERS[index % MARKERS.len()]),
            );
        }
        for (index, (position, car)) in labels.into_iter().zip(&status.participants).enumerate() {
            painter.circle_filled(position, 8., MARKERS[index % MARKERS.len()]);
            painter.text(
                position,
                egui::Align2::CENTER_CENTER,
                car.rank,
                egui::FontId::monospace(12.),
                Color32::BLACK,
            );
        }
        return None;
    }
    let cursor = response.hover_pos()?;
    if let Some(marker) = hover {
        response.clone().on_hover_text(marker.name());
    }
    let index = route
        .points
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            project(**a)
                .distance_sq(cursor)
                .total_cmp(&project(**b).distance_sq(cursor))
        })?
        .0;
    painter.circle_stroke(
        project(route.points[index]),
        6.,
        Stroke::new(1.5_f32, Color32::WHITE),
    );
    response.clicked().then_some(index)
}

fn telemetry(ui: &mut Ui, live: &Status) {
    egui::ScrollArea::vertical().show(ui, |ui| {
        for (index, car) in live.participants.iter().enumerate() {
            ui.separator();
            ui.colored_label(
                MARKERS[index % MARKERS.len()],
                format!("P{}   {}", car.rank, car.name),
            );
            ui.label(format!(
                "Lap {}   ·   Gates passed {}   ·   Route {:.0} m",
                car.lap, car.checkpoint, car.distance
            ));
            if index == 0 {
                ui.monospace(format!("{:.0} km/h", car.speed_kmh));
            } else {
                ui.monospace(format!(
                    "{:.0} km/h   Target {:.0} km/h",
                    car.speed_kmh, car.target_kmh
                ));
                ui.label(&car.action);
                if live.elapsed > 0. {
                    ui.monospace(format!(
                        "Steer {:+.2}   Aim {:.1} m",
                        car.steer,
                        car.position.distance(car.target)
                    ));
                }
                for (label, value, color) in [
                    ("Throttle", car.throttle, START),
                    ("Brake", car.brake, FINISH),
                ] {
                    ui.horizontal(|ui| {
                        ui.add_sized([62., 14.], egui::Label::new(label));
                        let value = value.clamp(0., 1.);
                        let size = egui::vec2((ui.available_width() - 44.).max(12.), 8.);
                        let (mut bar, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                        ui.painter().rect_filled(bar, 2., Color32::from_gray(55));
                        if value > 0. {
                            bar.set_width(size.x * value);
                            ui.painter().rect_filled(bar, 2., color);
                        }
                        ui.monospace(format!("{:.0}%", value * 100.));
                    });
                }
            }
        }
    });
}

impl RaceUi {
    pub(super) fn check_smoke(&self, status: &Status, dir: &Path) -> Result<()> {
        if status.participants.len() != self.settings.rivals.len() + 1
            || status
                .participants
                .iter()
                .any(|p| !p.position.is_finite() || !p.speed_kmh.is_finite())
        {
            return Err("Race roster or telemetry failed validation".into());
        }
        std::fs::write(
            dir.join("race-smoke.txt"),
            format!("event={}\n{status:#?}\n", self.settings.event),
        )
        .map_err(|e| e.to_string())?;
        if !status.elapsed.is_finite() || status.elapsed <= 0. {
            return Err("Race clock did not advance past the countdown".into());
        }
        if status.participants.len() > 1
            && status
                .participants
                .iter()
                .skip(1)
                .all(|car| car.speed_kmh < 1.)
        {
            return Err("No rival left the starting grid".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> RaceUi {
        RaceUi {
            events: MODES
                .iter()
                .map(|&mode| RaceEvent {
                    cash: 0,
                    id: format!("event-{mode:?}"),
                    name: mode.label().to_owned(),
                    mode,
                    laps: 2,
                    opponents: 2,
                    checkpoints: 3,
                    traffic: false,
                    police: true,
                    presets: vec![],
                })
                .collect(),
            ..Default::default()
        }
    }

    fn document() -> Document {
        let mut doc = Document::default();
        doc.project.world_profile = SceneKind::RaceTestingGrounds.profile().into();
        doc.add_layer("Main");
        doc
    }

    fn preview() -> Preview {
        Preview {
            points: vec![Vec3::ZERO, Vec3::Z, Vec3::X],
            start: Vec3::ZERO,
            finish: Vec3::X,
            checkpoints: vec![Vec3::Z],
            cameras: vec![],
            bonuses: vec![],
            fallback_legs: 0,
        }
    }

    #[test]
    fn modes_use_the_selected_grid_and_keep_drag_manual() {
        let mut ui = fixture();
        let mut doc = document();
        for (index, mode) in MODES.iter().enumerate() {
            ui.select(index);
            assert!(ui.apply(&mut doc).is_err(), "Play before preview is ready");
            ui.preview = Some(Ok(preview()));
            ui.apply(&mut doc).unwrap();
            let settings: Settings =
                serde_json::from_value(doc.project.extra[racing::FIELD].clone()).unwrap();
            assert_eq!(settings.event, ui.events[index].id);
            assert_eq!(
                settings.rivals.len(),
                if *mode == Mode::Tollbooth { 0 } else { 2 }
            );
            assert_eq!(settings.automatic, *mode != Mode::Drag);
            assert!(!settings.traffic);
            assert!(settings.police);
        }
    }

    #[test]
    fn changing_events_discards_old_previews_and_play_leaves_the_project_untouched() {
        let mut ui = fixture();
        let (send, replies) = mpsc::channel();
        let (requests, receive) = mpsc::channel();
        ui.reader = Some(Reader { requests, replies });
        let mut editor = EditorDocument::new(document()).unwrap();
        let original = editor.document().bytes();
        ui.poll(Path::new(""), &editor).unwrap();
        let previous = receive.try_recv().unwrap();
        ui.select(1);
        let current = receive.try_recv().unwrap();
        let reply = |id| send.send(Loaded::Preview(id, Ok(preview()))).unwrap();
        reply(previous);
        ui.poll(Path::new(""), &editor).unwrap();
        assert!(!ui.ready());
        reply(current.clone());
        ui.poll(Path::new(""), &editor).unwrap();
        assert!(ui.ready());
        let mut play = editor.document().clone();
        ui.apply(&mut play).unwrap();
        assert_eq!(editor.document().bytes(), original);
        ui.settings.difficulty = Difficulty::Hard;
        editor.edit("Store setup", |doc| ui.apply(doc)).unwrap();
        ui.poll(Path::new(""), &editor).unwrap();
        assert_eq!(ui.settings.difficulty, Difficulty::Hard);
        assert_eq!(ui.settings.event, current);
        editor.undo().unwrap();
        ui.poll(Path::new(""), &editor).unwrap();
        assert_eq!(ui.settings.event, ui.events[0].id);
    }

    #[test]
    fn camera_and_map_preserve_heading_and_scale_with_repeated_endpoints() {
        let route = [
            Vec3::ZERO,
            Vec3::X * 100.,
            Vec3::new(100., 3., 50.),
            Vec3::new(100., 3., 50.),
        ];
        let project = map_projection(
            &route,
            Rect::from_min_max(Pos2::ZERO, egui::pos2(200., 200.)),
        );
        assert_eq!(project(route[0]), egui::pos2(0., 50.));
        assert_eq!(project(route[3]), egui::pos2(200., 150.));
        for (index, expected) in [(0, Vec3::X), (3, Vec3::Z)] {
            let (eye, yaw, pitch) = camera(&route, index);
            assert!(eye.is_finite() && pitch < 0.);
            assert!(Vec3::new(yaw.sin(), 0., -yaw.cos()).dot(expected) > 0.999);
        }
    }

    #[test]
    fn close_racers_get_separate_rank_labels_at_the_map_edge() {
        let rect = Rect::from_min_max(Pos2::ZERO, egui::pos2(200., 160.));
        let mut occupied = vec![];
        for _ in 0..4 {
            let point = rank_position(egui::pos2(14., 14.), rect, &occupied);
            assert!(rect.shrink(8.).contains(point));
            assert!(occupied.iter().all(|p| p.distance(point) >= 16.));
            occupied.push(point);
        }
    }

    #[test]
    fn compact_setup_panel_draws_the_selected_route() {
        let mut ui = fixture();
        ui.select(0);
        ui.preview = Some(Ok(preview()));
        let output = egui::Context::default().run(egui::RawInput::default(), |ctx| {
            egui::SidePanel::right("setup")
                .exact_width(240.)
                .show(ctx, |panel| ui.setup(panel));
        });
        assert!(output.shapes.iter().any(|shape| matches!(&shape.shape,
            egui::Shape::LineSegment { stroke, .. } if stroke.color == LINE)));
    }

    #[test]
    fn selecting_a_row_changes_the_event_and_resets_the_preview() {
        let mut ui = fixture();
        ui.select(0);
        ui.preview = Some(Ok(preview()));
        let context = egui::Context::default();
        let mut frame = |events| {
            context.run(
                egui::RawInput {
                    events,
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(320., 640.))),
                    ..Default::default()
                },
                |ctx| {
                    egui::SidePanel::left("browser")
                        .exact_width(250.)
                        .show(ctx, |panel| ui.browser(panel));
                },
            )
        };
        let output = frame(vec![]);
        let pos = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(label) if label.galley.text().contains("Tollbooth  ·  Solo") => {
                    Some(label.pos + egui::vec2(10., 3.))
                }
                _ => None,
            })
            .expect("Tollbooth row in event browser");
        let button = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame(vec![egui::Event::PointerMoved(pos), button(true)]);
        frame(vec![button(false)]);
        assert_eq!(ui.settings.event, "event-Tollbooth");
        assert!(ui.settings.rivals.is_empty());
        assert!(!ui.ready());
    }
}
