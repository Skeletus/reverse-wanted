//! The same physical rectangles feed pointer dispatch and drawing. The stage
//! fills the window. Type and gutters scale from a 1280 x 720 safe area.
use super::*;
use egui::{
    epaint::{Mesh, Vertex},
    pos2, vec2, Align2, Color32 as C, Context, FontId, Painter, Rect, TextureHandle, TextureId,
};
use nfsmw_render::menu::lettering::*;
const PAPER: C = C::from_rgb(240, 247, 250);
const INK: C = C::from_rgb(14, 16, 20);
const YELLOW: C = C::from_rgb(255, 224, 38);
const DULL: C = C::from_rgb(170, 178, 187);
fn dark(a: u8) -> C {
    C::from_rgba_unmultiplied(12, 13, 17, a)
}
fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
fn ease(t: f32) -> f32 {
    1. - (1. - (t / 0.24).clamp(0., 1.)).powi(3)
}
use garage::money;
pub struct Skin {
    pub targets: Vec<(Rect, Cmd)>,
    atlas: [TextureHandle; 3],
    portraits: portraits::Portraits,
    gauges: garage::Gauges,
}
struct Canvas<'a> {
    p: Painter,
    atlas: [TextureId; 3],
    targets: &'a mut Vec<(Rect, Cmd)>,
    scale: f32,
    w: f32,
    h: f32,
    ease: f32,
    focus: f32,
    spanish: bool,
}
impl Skin {
    pub fn new(ctx: &Context, root: &Path) -> Self {
        // Use the renderer's original display face. Prefer installed condensed
        // text for secondary copy, with egui's bundled Unicode fallback.
        let mut fonts = egui::FontDefinitions::default();
        if let Ok(data) = std::fs::read(
            Path::new(&std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into()))
                .join("Fonts/ARIALNB.TTF"),
        ) {
            fonts
                .font_data
                .insert("narrow".into(), egui::FontData::from_owned(data));
            fonts
                .families
                .get_mut(&egui::FontFamily::Proportional)
                .unwrap()
                .insert(0, "narrow".into());
            ctx.set_fonts(fonts);
        }
        // Egui doesn't generate mip chains. Prefilter the outline coverage for
        // tabs and captions to prevent the fine diagonals from shimmering.
        let mask = atlas();
        let atlas = [2, 4, 8].map(|factor| {
            let side = SIDE as usize / factor;
            let mut sum = vec![0u32; side * side];
            for (i, &a) in mask.iter().enumerate() {
                sum[i / SIDE as usize / factor * side + i % SIDE as usize / factor] += a as u32;
            }
            let pixels = sum
                .into_iter()
                .map(|v| C::from_white_alpha((v / (factor * factor) as u32) as u8))
                .collect();
            ctx.load_texture(
                "Rockport caps",
                egui::ColorImage {
                    size: [side; 2],
                    pixels,
                },
                Default::default(),
            )
        });
        Self {
            targets: Vec::new(),
            atlas,
            portraits: portraits::Portraits::new(root),
            gauges: Default::default(),
        }
    }
    pub fn draw(&mut self, ctx: &Context, g: &Game, rows: &[Row], preview: &Preview, loaded: bool) {
        let screen = ctx.screen_rect();
        let w = screen.width();
        let h = screen.height();
        let motion = |time| {
            if g.settings.motion() {
                ease(g.time - time)
            } else {
                1.
            }
        };
        let mut c = Canvas {
            p: ctx.layer_painter(egui::LayerId::background()),
            atlas: self.atlas.each_ref().map(TextureHandle::id),
            targets: &mut self.targets,
            w,
            h,
            scale: g.settings.text_scale(),
            ease: motion(g.changed),
            focus: motion(g.moved),
            spanish: g.settings.spanish(),
        };
        let page = &g.page;
        if page == &Page::Drive {
            if g.settings.hud_visible() {
                c.drive(g);
            }
            if c.ease < 1. {
                c.fill(screen, C::from_black_alpha((195. * (1. - c.ease)) as u8));
            }
        } else if page == &Page::Loading {
            let l = g.loading.as_ref().unwrap();
            let label = [
                "Building the grid",
                "Preparing graphics",
                "Streaming streets",
                "Ready",
            ][l.stage];
            let tip=match l.trial.activity{
                Activity::Roam(_)=>"Open the world map and set a waypoint to follow the route on your minimap.",
                Activity::Objective(_)=>"Complete the target and evade the pursuit to bank your bounty.",
                _ if l.trial.event.as_ref().is_some_and(|id|g.book.races[id].mode==rockport_runtime::racing::Mode::Drag)=>"Drag events use manual shifting.",
                _=>"Watch the route on your minimap. Stay clear of traffic and use the full width of the road.",
            };
            c.fill(rect(w * 0.05, h - 118., w * 0.9, 82.), dark(222));
            c.title(
                rect(w * 0.05 + 18., h - 103., w * 0.5, 23.),
                label,
                PAPER,
                0.,
            );
            c.body(
                rect(w * 0.05 + 18., h - 76., w * 0.84, 34.),
                tip,
                17.,
                PAPER,
                0.,
            );
            c.title(
                rect(w * 0.7, h - 103., w * 0.25 - 20., 22.),
                &format!("{} / 3", l.stage),
                YELLOW,
                1.,
            );
            c.fill(
                rect(w * 0.05, h - 36., w * 0.9 * l.stage as f32 / 3., 4.),
                YELLOW,
            );
        } else {
            if page == &Page::Map {
                c.map(g, screen);
            }
            match page {
                Page::Main => {
                    let x = 0.05 * w;
                    c.fill(rect(x, 41., 5., 28.), YELLOW);
                    c.title(rect(x + 14., 44., 168., 22.), "Rockport", PAPER, 0.);
                    c.cards(g, rows);
                }
                Page::Hub(tab) => {
                    c.tabs(menu::TABS, *tab, false);
                    c.cards(g, rows);
                }
                Page::Name(_) | Page::Code => c.keyboard(g, rows),
                Page::Result => c.result(g, rows),
                _ => {
                    if let Page::Settings(tab) = page {
                        c.tabs(settings::CATEGORIES, *tab, false);
                    } else if let Page::Map = page {
                        c.tabs(atlas::FILTERS, g.map.as_ref().map_or(0, |m| m.filter), true);
                    } else {
                        c.title(rect(w * 0.05, 42., w * 0.45, 31.), &page.title(), PAPER, 0.);
                    }
                    c.list(g, rows);
                    if matches!(page,Page::Garage(garage::Page::Parts(part)) if part=="hud") {
                        self.gauges.draw(
                            &c.p,
                            &g.root,
                            &g.book,
                            &g.profile,
                            g.focus,
                            rect(w * 0.73 - 86., h - 248., 172., 172.),
                        );
                    }
                    if let Page::Rival(n) = page {
                        let r = g.book.rank(*n).unwrap();
                        c.portrait(self.portraits.get(ctx, *n), r, true);
                    } else if let Page::Rivals = page {
                        if let Some(r) = g.book.data.ranks.get(g.focus) {
                            c.portrait(self.portraits.get(ctx, r.rank), r, false);
                        }
                    }
                    if let Page::Letter(id) = page {
                        if let Some((from, title, body)) = g.media.message(*id) {
                            let area = rect(w * 0.05, 262., w * 0.47, 345.);
                            c.fill(area, dark(230));
                            c.body(
                                rect(area.left() + 16., area.top() + 10., area.width() - 32., 36.),
                                &format!("{from}   /   {title}"),
                                20.,
                                YELLOW,
                                0.,
                            );
                            c.wrap(
                                rect(
                                    area.left() + 16.,
                                    area.top() + 56.,
                                    area.width() - 32.,
                                    area.height() - 68.,
                                ),
                                body,
                                19.,
                                PAPER,
                            );
                        }
                    }
                }
            }
            if !matches!(page, Page::Map | Page::Result) {
                let car = if loaded {
                    garage::display_name(preview.model())
                } else {
                    "Loading"
                };
                c.ledger(g, car);
            }
            c.footer(g);
        }
        if let Some((i, end)) = g.song {
            let trax = *page == Page::Settings(settings::TRAX);
            if (trax || end > g.time) && !matches!(page, Page::Loading | Page::Map)
                && (*page != Page::Drive || g.settings.hud_visible()) && !g.media.call_active() {
                let track = settings::TRACKS[i];
                let (width, y) = match page {
                    Page::Settings(_) => (w * 0.445, 209.),
                    Page::Drive => (w * 0.29, h * 0.23),
                    Page::Main | Page::Hub(_) => (w * 0.315, 84.),
                    _ => (w * 0.315, h - 212.),
                };
                let slide = if trax || !g.settings.motion() { 1. } else { ease((end - g.time).min(g.time + 5. - end)) };
                let x = w * 0.95 - width + (1. - slide) * (width + w * 0.05);
                c.fill(rect(x, y, width, 82.), dark(233));
                c.fill(rect(x, y, 4., 82.), YELLOW);
                let line = |dy, h| rect(x + 17., y + dy, width - 32., h);
                c.title(line(10., 12.), "EA TRAX", YELLOW, 0.);
                c.body(line(4., 23.), "NOW PLAYING", 13., DULL, 1.);
                c.body(line(26., 26.), track.title, 21., PAPER, 0.);
                c.body(line(52., 23.), track.artist, 16., DULL, 0.);
            }
        }
        if let Some((message, end)) = &g.notice {
            if *end > g.time {
                let area = if matches!(page, Page::Garage(_)) {
                    rect(w * 0.05, h - 106., w * 0.45, 38.)
                } else {
                    rect(w * 0.24, h * 0.78, w * 0.52, 48.)
                };
                c.fill(area, dark(237));
                c.body(area.shrink(10.), message, 18., YELLOW, 0.5);
            }
        }
        if let Some(d) = &g.dialog {
            c.dialog(screen, d);
        }
    }
}
impl Canvas<'_> {
    fn text<'a>(&self, s: &'a str) -> &'a str {
        if self.spanish {
            settings::translate(s)
        } else {
            s
        }
    }
    fn fill(&self, r: Rect, color: C) {
        self.p.rect_filled(r, 0., color);
    }
    fn hit(&mut self, r: Rect, cmd: Cmd) {
        self.targets.push((r, cmd));
    }
    fn title(&self, r: Rect, label: &str, color: C, anchor: f32) {
        let letters = self.text(label).chars().map(|c| match c {
            'á' | 'Á' => b'A',
            'é' | 'É' => b'E',
            'í' | 'Í' => b'I',
            'ó' | 'Ó' => b'O',
            'ú' | 'Ú' => b'U',
            'ñ' | 'Ñ' => b'N',
            _ if c.is_ascii() => c.to_ascii_uppercase() as u8,
            _ => b' ',
        });
        let spacing = 1.45;
        let width = letters.clone().map(|b| glyph(b).0 + spacing).sum::<f32>() - spacing;
        if width <= 0. {
            return;
        }
        let sy = r.height() / CAP;
        let sx = (r.width() / width).min(sy * 0.78);
        let mut x = r.left() + anchor * (r.width() - width * sx);
        let pad = BORDER / SCALE;
        let pixels = r.height() * self.p.ctx().pixels_per_point();
        let mut mesh = Mesh::with_texture(
            self.atlas[if pixels >= 33. {
                0
            } else if pixels >= 17. {
                1
            } else {
                2
            }],
        );
        for b in letters {
            let (advance, path) = glyph(b);
            if !path.is_empty() {
                let [u, v] = origin(b).map(|v| v as f32);
                let base = mesh.vertices.len() as u32;
                for (i, j) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
                    let dx = i * (advance + 2. * pad);
                    let dy = j * (CAP + 2. * pad);
                    let y = (dy - pad) * sy;
                    mesh.vertices.push(Vertex {
                        pos: pos2(
                            x + (dx - pad) * sx + (r.height() / 2. - y) * 0.18,
                            r.top() + y,
                        ),
                        uv: pos2(
                            (u + dx * SCALE) / SIDE as f32,
                            (v + dy * SCALE) / SIDE as f32,
                        ),
                        color,
                    });
                }
                mesh.indices.extend_from_slice(&[
                    base,
                    base + 1,
                    base + 2,
                    base,
                    base + 2,
                    base + 3,
                ]);
            }
            x += (advance + spacing) * sx;
        }
        self.p.add(egui::Shape::mesh(mesh));
    }
    fn body(&self, r: Rect, text: &str, size: f32, color: C, align: f32) {
        let text = self.text(text);
        if text.is_empty() {
            return;
        }
        let size = (size * self.scale).min(r.height() * 0.98);
        let measure = |s| {
            self.p.layout_no_wrap(
                text.replace(['\n', '^'], " "),
                FontId::proportional(s),
                color,
            )
        };
        let mut line = measure(size);
        if line.size().x > r.width() {
            line = measure((size * r.width() / line.size().x).max(12.));
        }
        self.p.with_clip_rect(r).galley(
            pos2(
                r.left() + align * (r.width() - line.size().x),
                r.center().y - line.size().y * 0.5,
            ),
            line,
            color,
        );
    }
    fn wrap(&self, r: Rect, text: &str, size: f32, color: C) {
        let text = self.text(text);
        let layout = |s| {
            self.p.layout(
                text.replace('^', " "),
                FontId::proportional(s),
                color,
                r.width(),
            )
        };
        let mut size = size * self.scale;
        let mut block = layout(size);
        while block.size().y > r.height() && size > 13. {
            size -= 1.;
            block = layout(size);
        }
        self.p.with_clip_rect(r).galley(r.min, block, color);
    }
    fn ledger(&self, g: &Game, model: &str) {
        let x = self.w * 0.95;
        let rank = if g.slot.is_none() {
            "—".into()
        } else if g.profile.rank == 0 {
            "1".into()
        } else {
            g.profile.rank.to_string()
        };
        self.fill(rect(x - 298., 40., 298., 29.), dark(235));
        self.body(
            rect(x - 289., 41., 139., 27.),
            &model.to_uppercase(),
            16.,
            PAPER,
            1.,
        );
        self.body(
            rect(x - 144., 41., 42., 27.),
            &format!("#{rank}"),
            18.,
            YELLOW,
            0.5,
        );
        self.fill(rect(x - 96., 43., 96., 23.), YELLOW);
        self.title(
            rect(x - 90., 47., 84., 15.),
            &money(g.profile.cash),
            INK,
            0.5,
        );
    }
    fn tabs(&mut self, tabs: &[&str], active: usize, filter: bool) {
        let mut x = self.w * 0.05;
        for (i, label) in tabs.iter().enumerate() {
            let width = (label.len() as f32 * 7.6 + 32.).max(72.);
            let r = rect(x, 40., width - 1., 29.);
            self.fill(r, if i == active { PAPER } else { dark(218) });
            self.title(
                r.shrink2(vec2(10., 7.5)),
                label,
                if i == active { INK } else { PAPER },
                0.5,
            );
            self.hit(r, if filter { Cmd::Filter(i) } else { Cmd::Tab(i) });
            x += width;
        }
    }
    fn cards(&mut self, g: &Game, rows: &[Row]) {
        let main = g.page == Page::Main;
        for (i, row) in rows.iter().enumerate() {
            let compact = i >= 4;
            let (n, col, y, height) = if main {
                if compact {
                    (3, i - 4, self.h * 0.85, 40.)
                } else {
                    (4, i, self.h * 0.74, self.h * 0.105)
                }
            } else if compact {
                (2, i - 4, self.h * 0.878, 35.)
            } else {
                (
                    2,
                    i % 2,
                    self.h * if i < 2 { 0.135 } else { 0.59 },
                    self.h * 0.101,
                )
            };
            let width = (self.w * 0.9 + 3.) / n as f32;
            let r = rect(self.w * 0.05 + col as f32 * width, y, width - 3., height);
            let chosen = g.focus == i;
            let fg = match (chosen, row.enabled) {
                (true, true) => INK,
                (true, false) => C::from_gray(98),
                (false, true) => PAPER,
                _ => C::from_gray(140),
            };
            self.fill(
                r,
                if chosen {
                    PAPER
                } else {
                    dark(if main { 222 } else { 197 })
                },
            );
            if chosen {
                self.fill(rect(r.left(), r.top(), 3., height * self.focus), YELLOW);
            }
            let offset = 16. + if chosen { (1. - self.focus) * 9. } else { 0. };
            let mut text = r.shrink2(vec2(offset, 0.));
            if !row.enabled {
                self.title(
                    rect(r.right() - 28., r.center().y - 9., 15., 18.),
                    "_",
                    fg,
                    0.,
                );
                text.max.x -= 22.;
            }
            let size = if compact {
                18.
            } else if main {
                26.
            } else {
                31.
            };
            text.min.y += if compact {
                (height - size) * 0.5
            } else {
                height * 0.16
            };
            text.max.y = text.min.y + size;
            self.title(text, &row.title, fg, 0.);
            if !compact {
                self.body(
                    rect(text.left(), text.bottom() + 1., text.width(), 23.),
                    &row.value,
                    16.,
                    fg,
                    0.,
                );
            }
            self.hit(r, Cmd::Choose(i));
        }
    }
    fn keyboard(&mut self, g: &Game, rows: &[Row]) {
        let x = self.w * 0.05;
        let width = self.w * 0.445;
        self.title(rect(x, 98., width, 32.), &g.page.title(), PAPER, 0.);
        self.fill(rect(x, 157., width, 65.), dark(229));
        self.body(
            rect(x + 16., 160., width - 30., 60.),
            &format!("{}▏", g.text),
            30.,
            YELLOW,
            0.,
        );
        for (i, row) in rows.iter().enumerate() {
            let r = rect(
                x + (i % 10) as f32 * width / 10.,
                230. + (i / 10) as f32 * 56.,
                width / 10. - 3.,
                53.,
            );
            self.fill(r, if g.focus == i { PAPER } else { dark(218) });
            self.body(
                r,
                &row.title,
                23.,
                if g.focus == i { INK } else { PAPER },
                0.5,
            );
            self.hit(r, Cmd::Choose(i));
        }
        self.body(
            rect(x, 463., width, 32.),
            "Use 1–24 letters, numbers, dashes or underscores.",
            17.,
            PAPER,
            0.,
        );
    }
    fn list(&mut self, g: &Game, rows: &[Row]) {
        let settings = matches!(g.page, Page::Settings(_));
        let trax = g.page == Page::Settings(settings::TRAX);
        let tuning = matches!(g.page, Page::Garage(garage::Page::Tuning));
        let map = g.page == Page::Map;
        let x = self.w * 0.05 - (1. - self.ease) * 24.;
        let width = self.w * if map { 0.26 } else { 0.45 };
        let step = if map { 44. } else { 55. };
        let y = if settings { 115. } else { 104. };
        let count = ((self.h - 95. - y) / step).floor() as usize;
        let offset = g
            .focus
            .saturating_sub(count / 2)
            .min(rows.len().saturating_sub(count));
        if rows.is_empty() {
            let area = rect(x, y, width, 55.);
            self.fill(area, dark(225));
            self.body(area.shrink(12.), "No entries yet", 18., PAPER, 0.);
        }
        for (i, row) in rows.iter().enumerate().skip(offset).take(count) {
            let r = rect(x, y + (i - offset) as f32 * step, width, step - 2.);
            let active = g.focus == i;
            let color = match (active, row.enabled) {
                (true, true) => INK,
                (true, false) => C::from_gray(96),
                (false, true) => PAPER,
                _ => DULL,
            };
            self.fill(r, if active { PAPER } else { dark(220) });
            let inset = 16. + if active { (1. - self.focus) * 8. } else { 0. };
            let mut value = r.shrink2(vec2(14., 0.));
            let mut label = value;
            label.min.x = r.left() + inset;
            if map {
                label.max.y -= 18.;
                value.min.y += 17.;
                self.body(label, &row.title, 17., color, 0.);
                self.body(value, &row.value, 13., color, 0.);
            } else {
                value.min.x += width * 0.57;
                if !row.value.is_empty() {
                    label.max.x = value.left() - 12.;
                }
                if trax {
                    let track = settings::TRACKS[i];
                    let mut artist = label;
                    label.max.y -= 23.;
                    artist.min.y += 24.;
                    self.body(label, track.title, 16., color, 0.);
                    self.body(artist, track.artist, 14., if active { INK } else { DULL }, 0.);
                    if g.settings.now_playing() == Some(i) {
                        self.fill(rect(r.left(), r.top(), 5., r.height()), YELLOW);
                    }
                } else {
                    self.body(
                        label,
                        &row.title.to_uppercase(),
                        if settings { 15. } else { 18. },
                        color,
                        0.,
                    );
                }
                let adjust = (settings || tuning) && active && row.enabled;
                let value = if adjust {
                    value.shrink2(vec2(21., 0.))
                } else {
                    value
                };
                if let Some(v) = row.slider {
                    let bar = rect(value.left(), value.center().y - 3., value.width() - 47., 6.);
                    self.fill(bar, C::from_gray(108));
                    let end = bar.left() + bar.width() * v.clamp(0., 1.);
                    let start = if tuning { bar.center().x } else { bar.left() };
                    self.fill(
                        rect(start.min(end), bar.top(), (end - start).abs(), 6.),
                        color,
                    );
                    if tuning {
                        for i in 0..=10 {
                            let x = bar.left() + bar.width() * i as f32 * 0.1;
                            self.fill(
                                rect(x - 1., bar.top() - 3., 2., 12.),
                                if i == 5 { color } else { dark(135) },
                            );
                        }
                        self.fill(
                            rect(end - 3., bar.top() - 6., 6., 18.),
                            if active { INK } else { YELLOW },
                        );
                    }
                }
                self.body(value, &row.value.to_uppercase(), 16., color, 1.);
                if adjust {
                    self.body(
                        rect(value.left() - 28., r.top(), 24., r.height()),
                        "‹",
                        28.,
                        color,
                        0.5,
                    );
                    self.body(
                        rect(value.right() + 5., r.top(), 24., r.height()),
                        "›",
                        28.,
                        color,
                        0.5,
                    );
                }
            }
            self.hit(r, Cmd::Choose(i));
            if active && row.enabled && (settings || tuning) {
                self.hit(
                    rect(value.left() - 9., r.top(), 40., r.height()),
                    Cmd::Adjust(-1),
                );
                self.hit(
                    rect(r.right() - 36., r.top(), 36., r.height()),
                    Cmd::Adjust(1),
                );
            }
        }
        if count < rows.len() {
            let track = count as f32 * step;
            let unit = track / rows.len() as f32;
            self.fill(rect(x + width + 1., y, 3., track), dark(210));
            self.fill(
                rect(
                    x + width + 1.,
                    y + offset as f32 * unit,
                    3.,
                    count as f32 * unit,
                ),
                PAPER,
            );
        }
        if !matches!(
            g.page,
            Page::Rival(_) | Page::Rivals | Page::Letter(_) | Page::Map
        ) {
            if let Some(row) = rows.get(g.focus).filter(|r| !r.help.is_empty()) {
                let area = rect(
                    self.w * 0.505,
                    y,
                    self.w * 0.445,
                    if row.help.len() > 90 { 106. } else { 57. },
                );
                self.fill(area, dark(236));
                let help = if trax && !g.settings.music_available() {
                    "Music unavailable. Check the original game installation and audio device."
                } else { &row.help };
                self.wrap(area.shrink2(vec2(16., 9.)), help, 17., PAPER);
            }
        }
    }
    fn portrait(&self, id: Option<TextureId>, r: &Rank, full: bool) {
        let x = self.w * 0.513;
        let area = rect(x, 104., self.w * 0.437, 114.);
        self.fill(area, dark(228));
        if let Some(id) = id {
            self.p.image(
                id,
                rect(x, 104., 114., 114.),
                rect(0., 0., 1., 1.),
                C::WHITE,
            );
        }
        self.title(
            rect(x + 134., 118., area.width() - 157., 29.),
            &r.name,
            YELLOW,
            0.,
        );
        self.body(
            rect(x + 134., 150., area.width() - 150., 26.),
            &format!("{}   /   {}", r.full_name, garage::display_name(&r.model)),
            20.,
            PAPER,
            0.,
        );
        self.body(
            rect(x + 134., 178., area.width() - 150., 23.),
            &r.strength,
            17.,
            DULL,
            0.,
        );
        if full {
            let section = rect(self.w * 0.05, 330., self.w * 0.45, 264.);
            self.fill(section, dark(220));
            self.wrap(section.shrink(16.), &r.bio, 20., PAPER);
        }
    }
    fn result(&mut self, g: &Game, rows: &[Row]) {
        let Some(report) = g.trial().and_then(|t| t.report.as_ref()) else {
            return;
        };
        let x = self.w * 0.05;
        self.fill(rect(0., 0., self.w, 181.), dark(210));
        self.title(
            rect(x, 40., self.w * 0.65, 52.),
            report.reason,
            if report.won { YELLOW } else { PAPER },
            0.,
        );
        self.body(rect(x, 104., self.w * 0.9, 45.), &g.summary, 23., PAPER, 0.);
        for (i, row) in rows.iter().enumerate() {
            let r = rect(x + i as f32 * 321., self.h - 148., 316., 67.);
            self.fill(r, if i == g.focus { PAPER } else { dark(226) });
            self.title(
                r.shrink2(vec2(17., 21.)),
                &row.title,
                if i == g.focus { INK } else { PAPER },
                0.,
            );
            self.hit(r, Cmd::Choose(i));
        }
    }
    fn dialog(&mut self, screen: Rect, d: &Dialog) {
        self.targets.clear();
        self.fill(screen, C::from_black_alpha(176));
        let r = Rect::from_center_size(screen.center(), vec2(638., 190.));
        self.fill(r, dark(250));
        self.fill(rect(r.left(), r.top(), r.width(), 4.), YELLOW);
        self.wrap(
            r.shrink(22.).translate(vec2(0., 6.)).intersect(rect(
                r.left(),
                r.top(),
                r.width(),
                113.,
            )),
            &d.message,
            24.,
            PAPER,
        );
        for (i, label) in (if d.accept.is_some() {
            vec!["Cancel", "Confirm"]
        } else {
            vec!["OK"]
        })
        .iter()
        .enumerate()
        {
            let b = rect(r.left() + i as f32 * 320., r.bottom() - 58., 318., 58.);
            let selected = i == usize::from(d.yes && d.accept.is_some());
            self.fill(b, if selected { PAPER } else { C::from_gray(38) });
            self.title(
                b.shrink2(vec2(18., 19.)),
                label,
                if selected { INK } else { PAPER },
                0.,
            );
            self.hit(b, Cmd::Choose(i));
        }
    }
    fn footer(&mut self, g: &Game) {
        let mut x = self.w * 0.05;
        let mut hint = |key: &str, pad: &str, label: &str, cmd: Cmd| {
            let key = if g.gamepad { pad } else { key };
            let k = (key.len() as f32 * 8. + 12.).max(21.);
            let r = rect(x, self.h - 39., k + label.len() as f32 * 8.8 + 23., 29.);
            self.fill(r, dark(190));
            self.fill(rect(x + 5., r.top() + 5., k, 19.), PAPER);
            self.body(rect(x + 5., r.top() + 4., k, 21.), key, 14., INK, 0.5);
            self.body(
                rect(x + k + 12., r.top(), r.width() - k - 16., 29.),
                label,
                16.,
                PAPER,
                0.,
            );
            self.hit(r, cmd);
            x = r.right() + 3.;
        };
        hint(
            "ENTER",
            "A",
            if matches!(g.page, Page::Garage(garage::Page::Tuning)) {
                "RESET"
            } else if g.page == Page::Settings(settings::TRAX) {
                "LISTEN"
            } else if g.page == Page::Map {
                "START"
            } else {
                "SELECT"
            },
            Cmd::Accept,
        );
        hint(
            "ESC",
            "B",
            if g.page == Page::Main { "QUIT" } else { "BACK" },
            Cmd::Back,
        );
        match g.page {
            _ if g.page.browsing_cars() => {
                hint("←", "LEFT", "ROTATE LEFT", Cmd::Adjust(-1));
                hint("→", "RIGHT", "ROTATE RIGHT", Cmd::Adjust(1));
            }
            Page::Garage(garage::Page::Tuning) => {
                hint("←", "LEFT", "DECREASE", Cmd::Adjust(-1));
                hint("→", "RIGHT", "INCREASE", Cmd::Adjust(1));
            }
            Page::Hub(i) => hint(
                "Q / E",
                "LB / RB",
                "SECTIONS",
                Cmd::Tab((i + 1) % menu::TABS.len()),
            ),
            Page::Settings(i) => {
                hint("Q / E", "LB / RB", "CATEGORIES", Cmd::Tab((i + 1) % settings::CATEGORIES.len()));
                if i == settings::TRAX {
                    hint("F8", "F8", "SKIP SONG", Cmd::SkipSong);
                }
            }
            Page::Map => {
                hint("M", "START", "WAYPOINT", Cmd::Waypoint);
                hint("-", "L", "ZOOM OUT", Cmd::Adjust(-1));
                hint("+", "R", "ZOOM IN", Cmd::Adjust(1));
            }
            _ => (),
        }
    }
    fn map(&mut self, g: &Game, screen: Rect) {
        self.fill(screen, C::from_rgb(14, 18, 23));
        let Some(map) = &g.map else { return };
        let bounds = map.bounds(screen);
        self.p.image(
            map.texture.id(),
            bounds,
            rect(0., 0., 1., 1.),
            C::from_rgb(211, 217, 228),
        );
        for pos in &map.closed {
            let point = map.screen(bounds, *pos);
            self.p.line_segment(
                [point - vec2(4., 4.), point + vec2(4., 4.)],
                (3., C::from_rgb(235, 80, 64)),
            );
        }
        let mut active = None;
        for (i, m) in map
            .marks
            .iter()
            .filter(|m| m.matches(map.filter))
            .enumerate()
        {
            let pos = map.screen(bounds, m.position);
            if !screen.contains(pos) {
                continue;
            }
            let color = if m.locked {
                C::from_gray(101)
            } else if m.complete {
                C::from_rgb(101, 204, 169)
            } else {
                [PAPER, PAPER, YELLOW, C::LIGHT_BLUE, C::LIGHT_RED, C::KHAKI][m.kind]
            };
            let size = if m.locked { 5. } else { 9. };
            self.p.circle_filled(pos, size, color);
            self.p.circle_stroke(pos, size, (1.5, INK));
            self.p.text(
                pos,
                Align2::CENTER_CENTER,
                m.label(),
                FontId::proportional(size * 1.55),
                INK,
            );
            if i == g.focus {
                active = Some((pos, m));
            }
        }
        if g.roam() {
            if let Some(t) = g.trial() {
                let pos = map.screen(bounds, t.position);
                self.p.circle_filled(pos, 7., C::from_rgb(55, 175, 252));
                self.p.circle_stroke(pos, 10., (2., PAPER));
            }
        }
        if let Some((_, point)) = g.waypoint {
            self.p
                .circle_stroke(map.screen(bounds, point), 14., (3., C::LIGHT_BLUE));
        }
        if let Some((pos, m)) = active {
            self.p.circle_filled(pos, 10., YELLOW);
            self.p.text(
                pos,
                Align2::CENTER_CENTER,
                m.label(),
                FontId::proportional(16.),
                INK,
            );
            self.p
                .circle_stroke(pos, 17. + self.focus * 3., (3., YELLOW));
            let area = rect(self.w * 0.05, self.h - 120., self.w * 0.26, 52.);
            self.fill(area, dark(230));
            let detail = if m.locked {
                "Locked".to_owned()
            } else if let Some(t) = g.trial().filter(|_| g.roam()) {
                format!(
                    "{:.0} m    /    {}",
                    t.position.distance(m.position),
                    m.info
                )
            } else {
                m.info.clone()
            };
            let label = area.shrink2(vec2(10., 4.));
            self.body(label.with_max_y(label.center().y), &m.name, 20., YELLOW, 0.);
            self.body(label.with_min_y(label.center().y), &detail, 16., PAPER, 0.);
            self.hit(area, Cmd::Accept);
        }
    }
    fn drive(&mut self, g: &Game) {
        let Some(t) = g.trial() else { return };
        let info = if t.event.is_some()
            && g.session
                .as_ref()
                .is_some_and(RuntimeSession::in_post_race_chase)
        {
            Some("Evade the pursuit to secure the win".to_string())
        } else if t.at_site().is_some() {
            Some(format!(
                "{}    /    Visit location",
                if g.gamepad { "A" } else { "ENTER" }
            ))
        } else if let Some(o) = &t.goal {
            Some(goal(o))
        } else if t.finale.is_some() {
            Some(if t.bridge_open {
                "Follow the route to the bridge".into()
            } else {
                format!(
                    "Survive    /    {} s",
                    300u32.saturating_sub(t.status.seconds)
                )
            })
        } else if let Some((label, pos)) = &g.waypoint {
            Some(format!("{label}   /   {:.0} m", t.position.distance(*pos)))
        } else {
            None
        };
        if let Some(label) = info {
            let r = rect(self.w * 0.35, 35., self.w * 0.3, 39.);
            self.fill(r, dark(195));
            self.body(r.shrink(6.), &label, 18., PAPER, 0.5);
        }
    }
}
