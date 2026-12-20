//! Map symbols come from the same installed gates consumed by M9 and M11.
use crate::*;
use egui::{vec2, Pos2, Rect, TextureHandle, Vec2};
use nfsmw_formats::{event_barriers::races, minimap};

pub const FILTERS: &[&str] = &[
    "All",
    "Events",
    "Milestones",
    "Safe houses",
    "Dealers",
    "Shops",
    "Won",
    "Locked",
];

pub struct Mark {
    pub name: String,
    pub info: String,
    pub position: Vec3,
    pub activity: Activity,
    pub kind: usize,
    pub locked: bool,
    pub complete: bool,
}
impl Mark {
    pub fn matches(&self, filter: usize) -> bool {
        match filter {
            0 => true,
            6 => self.complete,
            7 => self.locked,
            k => self.kind == k && !self.locked,
        }
    }
    pub fn label(&self) -> &'static str {
        if self.locked {
            "×"
        } else if self.complete {
            "✓"
        } else {
            ["", "R", "!", "H", "D", "S"][self.kind]
        }
    }
}

pub struct Atlas {
    pub texture: TextureHandle,
    origin: [f32; 2],
    span: f32,
    gates: std::collections::HashMap<String, Vec3>,
    pub marks: Vec<Mark>,
    pub filter: usize,
    root: PathBuf,
    pub closed: Vec<Vec3>,
    pub zoom: f32,
    pub center: Vec2,
}
impl Atlas {
    pub fn load(root: &Path, ctx: &egui::Context) -> Result<Self, String> {
        let read = |path: &str| std::fs::read(root.join(path)).map_err(|e| e.to_string());
        let (origin, span) =
            minimap::track_info(&read("GLOBAL/GLOBALB.BUN")?).map_err(|e| e.to_string())?;
        let pixels =
            minimap::decode(&read("TRACKS/L2RA/MINI_MAP.BIN")?).map_err(|e| e.to_string())?;
        let texture = ctx.load_texture(
            "Rockport",
            egui::ColorImage::from_rgba_unmultiplied([1024; 2], &pixels),
            Default::default(),
        );
        let gates = races::catalog(&read("GLOBAL/gameplay.bin")?)
            .map_err(|e| e.to_string())?
            .into_iter()
            .map(|e| (e.name, point(e.start)))
            .collect();
        Ok(Self {
            texture,
            origin,
            span,
            gates,
            marks: vec![],
            filter: 0,
            zoom: 1.,
            center: vec2(0.5, 0.5),
            root: root.to_owned(),
            closed: vec![],
        })
    }
    pub fn refresh(&mut self, b: &Book, p: &Profile) {
        self.marks.clear();
        self.closed = b
            .rank(p.rank)
            .and_then(|r| rockport_runtime::racing::closed_roads(&self.root, &r.barriers).ok())
            .unwrap_or_default();
        for r in &b.data.ranks {
            let locked = r.rank < p.rank;
            for id in &r.races {
                let Some(&position) = self.gates.get(id) else {
                    continue;
                };
                let e = &b.races[id];
                self.marks.push(Mark {
                    name: e.name.clone(),
                    info: format!("{}   /   ${}   /   #{}", e.mode.label(), e.cash, r.rank),
                    position,
                    activity: Activity::Race(id.clone()),
                    kind: 1,
                    locked,
                    complete: p.won.contains(id),
                });
            }
            for o in &r.objectives {
                self.marks.push(Mark {
                    name: goal(o),
                    info: format!("{} bounty   /   #{}", o.bounty, r.rank),
                    position: point(o.camera.unwrap_or(o.start)),
                    activity: Activity::Objective(o.id.clone()),
                    kind: 2,
                    locked,
                    complete: p.milestones.contains(&o.id),
                });
            }
        }
        for site in &b.data.sites {
            let kind = match site.kind {
                SiteKind::Safehouse => 3,
                SiteKind::Dealer => 4,
                SiteKind::Shop => 5,
            };
            self.marks.push(Mark {
                name: ["", "", "", "Safe house", "Car lot", "Shop"][kind].into(),
                info: format!("Free roam   /   #{}", site.rank),
                position: point(site.gate),
                activity: Activity::Roam(Some(site.id.clone())),
                kind,
                locked: site.rank < p.rank,
                complete: false,
            });
        }
        self.marks.sort_by_key(|m| (m.locked, m.complete, m.kind));
    }
    pub fn uv(&self, p: Vec3) -> Vec2 {
        vec2(
            (p.x - self.origin[0]) / self.span,
            1. + (self.origin[1] + p.z) / self.span,
        )
    }
    pub fn bounds(&self, screen: Rect) -> Rect {
        let side = (screen.height() - 102.).min(screen.width() * 0.67) * self.zoom;
        Rect::from_min_size(
            screen.center() + vec2(screen.width() * 0.14, 19.) - self.center * side,
            Vec2::splat(side),
        )
    }
    pub fn screen(&self, bounds: Rect, p: Vec3) -> Pos2 {
        bounds.min + self.uv(p) * bounds.width()
    }
    pub fn pan(&mut self, d: Vec2) {
        self.center = (self.center + d / self.zoom).clamp(Vec2::ZERO, Vec2::splat(1.));
    }
    pub fn scale(&mut self, delta: f32) {
        self.zoom = (self.zoom * 1.25_f32.powf(delta)).clamp(0.8, 8.);
    }
    pub fn select(&mut self, index: usize) {
        if let Some(mark) = self.marks.get(index) {
            let uv = self.uv(mark.position);
            if ((uv - self.center) * self.zoom).abs().max_elem() > 0.39 {
                let edge = (0.5 / self.zoom).min(0.5);
                self.center = uv.clamp(Vec2::splat(edge), Vec2::splat(1. - edge));
            }
        }
    }
    pub fn hit(&self, screen: Rect, p: Pos2) -> Option<usize> {
        let bounds = self.bounds(screen);
        let radius = (screen.height() * 0.018).max(9.);
        self.marks
            .iter()
            .enumerate()
            .filter(|(_, m)| m.matches(self.filter))
            .map(|(i, m)| (i, self.screen(bounds, m.position).distance(p)))
            .filter(|(_, d)| *d <= radius)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }
}
