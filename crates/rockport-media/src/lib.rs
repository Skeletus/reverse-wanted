//! Presentation of installed media. This component cannot advance a career.
mod cues;
mod decoder;
mod ending;
pub mod portraits;
#[cfg(test)]
mod tests;
pub use cues::{after, before, delivered};

use decoder::{bounded, Call, Movie};
use egui::{Align2, Color32, FontId, Pos2, Rect, RichText, Vec2};
use nfsmw_formats::language::english_label;
use rockport_runtime::{
    career::{Book, Profile},
    MasterGain,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

struct Message {
    from: String,
    subject: String,
    body: String,
}
fn messages(language: &[u8]) -> BTreeMap<u32, Message> {
    let mut entries = BTreeMap::new();
    // The native UI probes 0x96 entries and formats each key from an unsigned byte.
    for id in 0..0x96 {
        let string = |suffix: &str| {
            let key = format!("SMS_MESSAGE_{id}{suffix}")
                .bytes()
                .fold(u32::MAX, |h, c| {
                    h.wrapping_mul(33).wrapping_add(u32::from(c))
                });
            english_label(language, key)
                .ok()
                .map(|s| s.replace('^', "\n"))
        };
        if let Some(body) = string("") {
            if let (Some(from), Some(subject)) = (string("_FROM"), string("_SUBJECT")) {
                entries.insert(
                    id,
                    Message {
                        from,
                        subject,
                        body,
                    },
                );
            }
        }
    }
    entries
}
type Captions = Vec<(u16, String)>;

fn captions(data: &[u8], language: &[u8]) -> Captions {
    let mut result = Vec::new();
    for row in data.chunks_exact(8) {
        let t = u16::from_le_bytes([row[0], row[1]]);
        if t == u16::MAX {
            break;
        }
        let key = u32::from_le_bytes(row[4..8].try_into().unwrap());
        let line = if key == 0x001a20ba {
            String::new()
        } else {
            english_label(language, key)
                .unwrap_or_default()
                .replace('^', "\n")
        };
        result.push((t, line));
    }
    result
}

fn credits(path: &Path) -> Result<Vec<String>, String> {
    let bytes = bounded(File::open(path).map_err(|e| e.to_string())?, 1024 * 1024)?;
    if !bytes.starts_with(&[0xff, 0xfe]) || bytes.len() % 2 != 0 {
        return Err("Unsupported credits encoding".into());
    }
    let text = String::from_utf16(
        &bytes[2..]
            .chunks_exact(2)
            .map(|p| u16::from_le_bytes([p[0], p[1]]))
            .collect::<Vec<_>>(),
    )
    .map_err(|e| e.to_string())?;
    Ok(text.lines().map(|s| s.trim().to_owned()).collect())
}

enum Showing {
    Clip(Movie, Captions),
    Roll(Instant, Vec<String>),
}

// Tables accepted by the single-byte glyph mapper. The speech bank for
// telephone calls has no per-language suffix, unlike the story movies.
const LANGUAGES: &[&str] = &[
    "English", "Danish", "Dutch", "Finnish", "French", "German", "Italian", "Polish", "Spanish", "Swedish",
];
fn table(root: &Path, language: &str) -> Option<Vec<u8>> {
    let f = File::open(root.join("LANGUAGES").join(format!("{language}.bin"))).ok()?;
    bounded(f, 4 * 1024 * 1024).ok()
}
pub fn locales(root: &Path) -> (Vec<&'static str>, Vec<&'static str>) {
    let mut text = Vec::new();
    let mut speech = Vec::new();
    let key = b"SMS_MESSAGE_10".iter().fold(u32::MAX, |n, &c| n.wrapping_mul(33).wrapping_add(c as u32));
    for &name in LANGUAGES {
        if table(root, name).is_some_and(|bytes| english_label(&bytes, key).is_ok()) {
            text.push(name);
        }
        let path = format!("storyfmv_rac01_{}_pal.vp6", name.to_ascii_lowercase());
        if root.join("MOVIES").join(path).is_file() {
            speech.push(name);
        }
    }
    (text, speech)
}

fn movies(root: &Path, language: &str) -> BTreeMap<String, PathBuf> {
    let suffix = format!("_{}_pal.vp6", language.to_ascii_lowercase());
    let mut files = BTreeMap::new();
    for item in fs::read_dir(root.join("MOVIES")).into_iter().flatten().flatten() {
        let file = item.file_name().to_string_lossy().to_ascii_lowercase();
        if let Some(name) = file.strip_suffix(&suffix) {
            files.insert(name.to_owned(), item.path());
        } else if let Some(name) = file.strip_suffix("_english_pal.vp6") {
            files.entry(name.to_owned()).or_insert_with(|| item.path());
        }
    }
    files
}

pub struct Media {
    pub ending: Option<ending::Ending>,
    pub subtitles: bool,
    root: PathBuf,
    master: MasterGain,
    language: Vec<u8>,
    text_locale: String,
    movie_locale: String,
    messages: BTreeMap<u32, Message>,
    movies: BTreeMap<String, PathBuf>,
    showing: Option<Showing>,
    call: Option<(u32, Call)>,
    phone_hit: Option<(Rect, Rect)>,
    selected: Option<u32>,
    alert: Option<(Instant, String)>,
}

impl Media {
    pub fn load(root: &Path, master: MasterGain) -> Self {
        let language = table(root, "English").unwrap_or_default();
        let messages = messages(&language);
        Self {
            ending: None,
            subtitles: true,
            root: root.into(),
            master,
            language,
            text_locale: "English".into(),
            movie_locale: "English".into(),
            messages,
            movies: movies(root, "English"),
            showing: None,
            call: None,
            phone_hit: None,
            selected: None,
            alert: None,
        }
    }
    /// Existing clips keep their current decoder and captions through the cut.
    pub fn set_language(&mut self, text: &str, speech: &str) {
        if text != self.text_locale && LANGUAGES.contains(&text) {
            if let Some(data) = table(&self.root, text) {
                let translated = messages(&data);
                if !translated.is_empty() {
                    self.messages = translated;
                    self.language = data;
                    self.text_locale = text.to_owned();
                }
            }
        }
        if speech != self.movie_locale && LANGUAGES.contains(&speech) {
            self.movies = movies(&self.root, speech);
            self.movie_locale = speech.to_owned();
        }
    }
    pub fn screening(&self) -> bool {
        self.ending.is_some() || self.showing.is_some()
    }
    pub fn call_active(&self) -> bool {
        self.call.is_some()
    }
    pub fn end_call(&mut self) {
        self.call = None;
        self.phone_hit = None;
    }
    /// The standalone host routes pointer events itself. Consume the whole
    /// foreground popup before dispatching to a location or underlying menu.
    pub fn phone_pointer(&mut self, point: Pos2, click: bool) -> bool {
        let Some((panel, end)) = self.phone_hit else {
            return false;
        };
        if end.contains(point) {
            if click {
                self.end_call();
            }
            return true;
        }
        panel.contains(point)
    }
    pub fn skip(&mut self) {
        self.ending = None;
        self.showing = None;
        self.end_call();
    }
    pub fn message(&self, id: u32) -> Option<(&str, &str, &str)> {
        self.messages.get(&id).map(|m| (m.from.as_str(), m.subject.as_str(), m.body.as_str()))
    }
    pub fn recorded(&self, id: u32) -> bool {
        cues::cue(id).is_some()
    }
    pub fn play(&mut self, name: &str) -> Result<(), String> {
        let next = if name == "credits" {
            let path = format!("CREDITS/{}.TXT", self.text_locale.to_ascii_uppercase());
            let lines = credits(&self.root.join(path))
                .or_else(|_| credits(&self.root.join("CREDITS/NA_ENGLISH.TXT")))?;
            Showing::Roll(Instant::now(), lines)
        } else {
            let path = self
                .movies
                .get(name)
                .ok_or_else(|| format!("Missing local movie {name}"))?;
            let subtitles = File::open(self.root.join("SUBTITLES").join(name))
                .ok()
                .and_then(|f| bounded(f, 256 * 1024).ok())
                .map(|data| captions(&data, &self.language))
                .unwrap_or_default();
            Showing::Clip(Movie::new(path, self.master.clone())?, subtitles)
        };
        self.end_call();
        self.showing = Some(next);
        Ok(())
    }
    pub fn has_epilogue(&self) -> bool {
        self.movies.contains_key("storyfmv_epi138")
    }
    pub fn start_ending(&mut self, meshes: Vec<Vec<usize>>) {
        self.end_call();
        match ending::Ending::load_assets(&self.root, meshes) {
            Ok(mut scene) => {
                if let Err(e) = scene.score(&self.root, self.master.clone()) {
                    self.alert(e)
                }
                self.ending = Some(scene)
            }
            Err(e) => self.alert(format!("Ending scene unavailable ({e})")),
        }
    }
    pub fn call(&mut self, id: u32) -> Result<(), String> {
        let (bank, slot) = cues::cue(id).ok_or("No recording associated with this message")?;
        self.call = Some((id, Call::new(&self.root, bank, slot, self.master.clone())?));
        self.phone_hit = None;
        Ok(())
    }
    fn alert(&mut self, message: String) {
        self.alert = Some((Instant::now(), message));
    }
    /// Only compare two states of the same slot after a successful commit.
    pub fn notify(&mut self, book: &Book, previous: &Profile, profile: &Profile) {
        let old = delivered(book, previous, false);
        let new = delivered(book, profile, false);
        let messages: Vec<_> = new
            .difference(&old)
            .filter_map(|id| self.messages.get(id))
            .collect();
        if let Some(first) = messages.first() {
            let suffix = if messages.len() > 1 {
                format!("  (+{})", messages.len() - 1)
            } else {
                String::new()
            };
            self.alert(format!(
                "Inbox  ·  {}  ·  {}{suffix}",
                first.from, first.subject
            ));
        }
    }
    pub fn library(&mut self, ui: &mut egui::Ui) {
        ui.collapsing(
            format!("Message archive · {} entries", self.messages.len()),
            |ui| {
                for (&id, msg) in &self.messages {
                    ui.collapsing(format!("{id} · {} · {}", msg.from, msg.subject), |ui| {
                        ui.label(&msg.body);
                    });
                }
            },
        );
        ui.collapsing(
            format!("Movies and credits · {} clips", self.movies.len()),
            |ui| {
                let mut start = None;
                for name in self.movies.keys().map(String::as_str).chain(["credits"]) {
                    if ui.button(name).clicked() {
                        start = Some(name.to_owned())
                    }
                }
                if let Some(name) = start {
                    if let Err(e) = self.play(&name) {
                        self.alert(e)
                    }
                }
            },
        );
        ui.collapsing("Phone recordings", |ui| {
            for (group, row) in cues::BANKS.iter().enumerate() {
                ui.collapsing(format!("CellCall {group}"), |ui| {
                    for &id in *row {
                        if id == 0 {
                            continue;
                        }
                        let label = self.messages.get(&id).map_or_else(
                            || format!("Audio {id}"),
                            |msg| format!("{id} · {} · {}", msg.from, msg.subject),
                        );
                        if ui.button(label).clicked() {
                            if let Err(e) = self.call(id) {
                                self.alert(e)
                            }
                        }
                    }
                });
            }
        });
    }

    /// The caller commits a read receipt through the profile's ordinary save transaction.
    pub fn inbox(
        &mut self,
        ui: &mut egui::Ui,
        available: &BTreeSet<u32>,
        read: &BTreeSet<u32>,
    ) -> Option<u32> {
        let mut receipt = None;
        if self.messages.is_empty() {
            ui.label("No English messages in the installed language table.");
            return None;
        }
        let mut ids = available
            .iter()
            .copied()
            .filter(|id| self.messages.contains_key(id))
            .collect::<Vec<_>>();
        ids.sort_by_key(|id| (read.contains(id), std::cmp::Reverse(*id)));
        let unread = ids.iter().filter(|id| !read.contains(id)).count();
        ui.label(format!("{} messages · {unread} new", ids.len()));
        egui::ScrollArea::vertical()
            .id_source("career messages")
            .max_height(168.)
            .show(ui, |ui| {
                for id in ids {
                    let message = &self.messages[&id];
                    let title = format!("{}   {}", message.from, message.subject);
                    let title = if read.contains(&id) {
                        RichText::new(title)
                    } else {
                        RichText::new(title).strong()
                    };
                    if ui
                        .selectable_label(Some(id) == self.selected, title)
                        .clicked()
                    {
                        self.selected = Some(id);
                        if !read.contains(&id) {
                            receipt = Some(id)
                        }
                    }
                }
            });
        if let Some(id) = self.selected.filter(|id| available.contains(id)) {
            if let Some(message) = self.messages.get(&id) {
                ui.separator();
                ui.strong(format!("{} · {}", message.from, message.subject));
                ui.label(&message.body);
                if cues::cue(id).is_some() && ui.button("Play voice message").clicked() {
                    if let Err(e) = self.call(id) {
                        self.alert(e)
                    }
                }
            }
        }
        receipt
    }

    /// Only movies and credits are modal. Phone recordings continue while driving.
    pub fn overlay(&mut self, ctx: &egui::Context) -> bool {
        self.phone_hit = None;
        if let Some(scene) = &mut self.ending {
            ctx.request_repaint();
            if scene.finished() || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.ending = None;
                // Let the playlist advance on this frame.
                return false;
            }
            return true;
        }
        if let Some((id, call)) = &mut self.call {
            let id = *id;
            let active = match call.active() {
                Ok(active) => active,
                Err(e) => {
                    self.alert(e);
                    false
                }
            };
            let mut stop = !active;
            if active {
                ctx.request_repaint_after(Duration::from_millis(60));
                let mut end = Rect::NOTHING;
                let panel = egui::Area::new(egui::Id::new("career call"))
                    .order(egui::Order::Foreground)
                    .anchor(Align2::CENTER_TOP, [0., 40.])
                    .show(ctx, |ui| {
                        egui::Frame::popup(ui.style()).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if let Some(msg) =
                                    self.messages.get(&if id == 14 { 10 } else { id })
                                {
                                    ui.strong(&msg.from);
                                    ui.label(&msg.subject);
                                } else {
                                    ui.label("Phone");
                                }
                                let button = ui.small_button("End call");
                                end = button.rect;
                                stop = button.clicked();
                            });
                        });
                    });
                self.phone_hit = Some((panel.response.rect, end));
            }
            if stop {
                self.end_call();
            }
        }
        if let Some((since, message)) = &mut self.alert {
            if self.showing.is_some() {
                *since = Instant::now();
            }
            if since.elapsed() < Duration::from_secs(6) {
                egui::Area::new(egui::Id::new("career alert"))
                    .order(egui::Order::Foreground)
                    .anchor(Align2::CENTER_BOTTOM, [0., -32.])
                    .show(ctx, |ui| {
                        egui::Frame::popup(ui.style()).show(ui, |ui| {
                            ui.label(message.as_str());
                        });
                    });
            } else {
                self.alert = None
            }
        }
        let Some(showing) = &mut self.showing else {
            return false;
        };
        ctx.request_repaint_after(Duration::from_millis(16));
        let rect = ctx.screen_rect();
        let mut stop = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let mut error = None;
        egui::Area::new(egui::Id::new("career screening"))
            .order(egui::Order::Foreground)
            .fixed_pos(rect.min)
            .movable(false)
            .show(ctx, |ui| {
                ui.set_min_size(rect.size());
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, 0., Color32::BLACK);
                match showing {
                    Showing::Clip(movie, cues) => {
                        match movie.advance(ctx) {
                            Ok(active) => stop |= !active,
                            Err(e) => {
                                stop = true;
                                error = Some(e)
                            }
                        }
                        if let Some(texture) = &movie.texture {
                            let size = texture.size_vec2();
                            let scale = (rect.width() / size.x).min(rect.height() / size.y);
                            let canvas = Rect::from_center_size(rect.center(), size * scale);
                            painter.image(
                                texture.id(),
                                canvas,
                                Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                                Color32::WHITE,
                            );
                            let tick = (movie.seconds() * 10.) as u16;
                            if let Some((_, line)) =
                                cues.iter().rev().find(|(time, _)| *time <= tick)
                            {
                                if self.subtitles && !line.is_empty() {
                                    let font =
                                        FontId::proportional((rect.height() / 34.).clamp(14., 28.));
                                    let text = painter.layout(
                                        line.clone(),
                                        font,
                                        Color32::WHITE,
                                        rect.width() * 0.8,
                                    );
                                    let origin = canvas.center_bottom()
                                        - Vec2::new(text.size().x / 2., text.size().y + 20.);
                                    painter.rect_filled(
                                        Rect::from_min_size(origin, text.size()).expand(6.),
                                        4.,
                                        Color32::from_black_alpha(205),
                                    );
                                    painter.galley(origin, text, Color32::WHITE);
                                }
                            }
                        } else {
                            painter.text(
                                rect.center(),
                                Align2::CENTER_CENTER,
                                "Loading movie…",
                                FontId::proportional(18.),
                                Color32::WHITE,
                            );
                        }
                        if let Some(e) = &movie.audio_error {
                            painter.text(
                                rect.left_top() + Vec2::splat(16.),
                                Align2::LEFT_TOP,
                                e,
                                FontId::proportional(14.),
                                Color32::LIGHT_RED,
                            );
                        }
                    }
                    Showing::Roll(start, lines) => {
                        let y0 = rect.bottom() - start.elapsed().as_secs_f32() * 58.;
                        let spacing = 27.;
                        let first = ((rect.top() - y0) / spacing).max(0.) as usize;
                        for (i, line) in lines.iter().enumerate().skip(first) {
                            let y = y0 + i as f32 * spacing;
                            if y > rect.bottom() {
                                break;
                            }
                            painter.text(
                                Pos2::new(rect.center().x, y),
                                Align2::CENTER_CENTER,
                                line,
                                FontId::proportional(19.),
                                Color32::WHITE,
                            );
                        }
                        stop |= first >= lines.len();
                    }
                }
                let button = Rect::from_min_size(
                    rect.right_top() + Vec2::new(-105., 15.),
                    Vec2::new(90., 30.),
                );
                stop |= ui.put(button, egui::Button::new("Skip")).clicked();
            });
        if stop {
            self.showing = None;
        }
        if let Some(e) = error {
            self.alert(e)
        }
        true
    }
}
