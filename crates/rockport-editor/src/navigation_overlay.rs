use egui::{Color32, Pos2, Rect, Stroke};
use glam::{Mat4, Vec3, Vec4};
use rockport_world::navigation::{EventRouteState, NativeRouteOptions, Network, Route};
use std::{
    collections::{BTreeSet, HashSet},
    path::Path,
};

#[derive(Default)]
pub struct Overlay {
    pub network: Option<Network>,
    enabled: bool,
    start: String,
    goal: String,
    route: Option<Route>,
    selected_lanes: HashSet<u32>,
    status: Option<String>,
    native: bool,
    type_one_lanes: bool,
    event_rules: bool,
    event_name: String,
    closed_segments: String,
    closed_shortcut_roads: String,
    event_state: EventRouteState,
}

pub fn load(path: &Path) -> Result<Network, String> {
    let read = || -> Result<Network, Box<dyn std::error::Error>> {
        let file = std::fs::File::open(path)?;
        let data = serde_json::from_reader(std::io::BufReader::new(file))?;
        Ok(Network::new(data)?)
    };
    read().map_err(|error| format!("Navigation data {}: {error}", path.display()))
}

impl Overlay {
    pub fn set_native_rules(&mut self, options: NativeRouteOptions) {
        self.type_one_lanes = options.require_type_one_lanes;
        self.event_rules = options.event.is_some() || options.event_name.is_some();
        self.event_name = options.event_name.unwrap_or_default();
        self.event_state = options.event.unwrap_or_default();
        let ids = |values: &BTreeSet<u16>| {
            values
                .iter()
                .map(u16::to_string)
                .collect::<Vec<_>>()
                .join(",")
        };
        self.closed_segments = ids(&self.event_state.closed_segments);
        self.closed_shortcut_roads = ids(&self.event_state.closed_shortcut_roads);
    }

    fn native_options(&self) -> Result<NativeRouteOptions, String> {
        let event = self
            .event_rules
            .then(|| {
                Ok::<_, String>(EventRouteState {
                    closed_segments: parse_ids(&self.closed_segments, "segment")?,
                    closed_shortcut_roads: parse_ids(&self.closed_shortcut_roads, "road")?,
                    ..self.event_state.clone()
                })
            })
            .transpose()?;
        Ok(NativeRouteOptions {
            require_type_one_lanes: self.type_one_lanes,
            event,
            event_name: (self.event_rules && !self.event_name.trim().is_empty())
                .then(|| self.event_name.trim().to_owned()),
        })
    }

    fn load_native(&mut self, game_root: &Path) -> Result<(), String> {
        if self.network.is_none() {
            self.network = Some(Network::load_installed(game_root)?);
            self.native = true;
        }
        Ok(())
    }

    pub fn show_route(&mut self, game_root: &Path, start: u32, goal: u32) -> Result<(), String> {
        self.load_native(game_root)?;
        self.enabled = true;
        self.start = start.to_string();
        self.goal = goal.to_string();
        self.select_route(game_root, Some((start, goal)));
        self.route.as_ref().map(|_| ()).ok_or_else(|| {
            self.status
                .clone()
                .unwrap_or_else(|| format!("No directed route from {start} to {goal}"))
        })
    }

    pub fn route(&self) -> Option<&Route> {
        self.route.as_ref()
    }

    fn select_route(&mut self, game_root: &Path, endpoints: Option<(u32, u32)>) {
        self.selected_lanes.clear();
        self.route = None;
        self.status = None;
        let Some((network, (start, goal))) = self.network.as_ref().zip(endpoints) else {
            self.status = Some("Enter numeric start and goal IDs".into());
            return;
        };
        let found = if self.native {
            self.native_options().and_then(|mut options| {
                network.resolve_route_event(game_root, &mut options)?;
                network
                    .route_with_native_rules(start, goal, &options)
                    .map_err(|error| error.to_string())
            })
        } else {
            Ok(network.route(start, goal, |_, _, length| Some(length)))
        };
        match found {
            Ok(Some(route)) => {
                self.selected_lanes.extend(route.lanes.iter().copied());
                self.route = Some(route);
            }
            Ok(None) => {
                self.status = Some(format!(
                    "No directed route from {start} to {goal} under these rules"
                ))
            }
            Err(error) => self.status = Some(error),
        }
    }

    pub fn controls(&mut self, ctx: &egui::Context, game_root: &Path) {
        egui::TopBottomPanel::top("road_navigation").show(ctx, |ui| {
            ui.horizontal(|ui| {
                let toggled = ui.checkbox(&mut self.enabled, "Road navigation").changed();
                if !self.enabled {
                    return;
                }
                if toggled && self.network.is_none() {
                    self.status = self.load_native(game_root).err();
                }
                if self.network.is_none() {
                    if let Some(status) = &self.status {
                        ui.label(status);
                    }
                    return;
                }
                ui.label(if self.native {
                    "Start edge"
                } else {
                    "Start lane"
                });
                let start_changed = ui
                    .add(egui::TextEdit::singleline(&mut self.start).desired_width(65.))
                    .changed();
                ui.label(if self.native {
                    "Goal edge"
                } else {
                    "Goal lane"
                });
                let goal_changed = ui
                    .add(egui::TextEdit::singleline(&mut self.goal).desired_width(65.))
                    .changed();
                let clear = ui.button("Clear").clicked();
                if start_changed || goal_changed || clear {
                    self.route = None;
                    self.selected_lanes.clear();
                    self.status = None;
                }
                if ui.button("Find shortest route").clicked() {
                    let endpoints = self
                        .start
                        .trim()
                        .parse::<u32>()
                        .ok()
                        .zip(self.goal.trim().parse::<u32>().ok());
                    self.select_route(game_root, endpoints);
                }
                if let Some(route) = &self.route {
                    let unit = if self.native { "edges" } else { "lanes" };
                    ui.label(format!(
                        "{} {unit} · {:.0} m",
                        route.lanes.len(),
                        route.cost
                    ));
                }
                if let Some(status) = &self.status {
                    ui.label(status);
                }
                ui.colored_label(NODE, "Nodes");
                ui.colored_label(LANE, if self.native { "Road edges" } else { "Lanes" });
                ui.colored_label(LINK, "Connections");
                ui.colored_label(ROUTE, "Selected route");
            });
            if self.enabled && self.native {
                ui.horizontal(|ui| {
                    let mut changed = ui
                        .checkbox(&mut self.type_one_lanes, "Require type-1 lanes")
                        .changed();
                    changed |= ui.checkbox(&mut self.event_rules, "Event rules").changed();
                    if self.event_rules {
                        changed |= ui
                            .add(
                                egui::TextEdit::singleline(&mut self.event_name)
                                    .desired_width(165.)
                                    .hint_text("Package/event name"),
                            )
                            .changed();
                        ui.label("Closed segments");
                        changed |= ui
                            .add(
                                egui::TextEdit::singleline(&mut self.closed_segments)
                                    .desired_width(100.),
                            )
                            .changed();
                        if !self.event_state.barriers.is_empty() {
                            ui.label(format!(
                                "{} barrier lines loaded",
                                self.event_state.barriers.len()
                            ));
                        }
                        ui.label("Closed shortcut roads");
                        changed |= ui
                            .add(
                                egui::TextEdit::singleline(&mut self.closed_shortcut_roads)
                                    .desired_width(100.),
                            )
                            .changed();
                    }
                    if changed {
                        self.route = None;
                        self.selected_lanes.clear();
                        self.status = None;
                    }
                    if let Ok(id) = self.start.trim().parse::<u32>() {
                        if let Some(edge) = self
                            .network
                            .as_ref()
                            .and_then(|network| network.native_edge_rules(id))
                        {
                            let count =
                                |value: Option<u8>| value.map_or("?".into(), |n| n.to_string());
                            ui.label(format!(
                                "Start lanes {} → {}",
                                count(edge.departure_lanes),
                                count(edge.arrival_lanes)
                            ));
                            if let Some(road) = edge.road {
                                ui.label(format!("Road {road}"));
                            }
                        }
                    }
                });
            }
        });
    }

    pub fn paint(&self, ui: &egui::Ui, rect: Rect, matrix: Mat4) {
        if !self.enabled {
            return;
        }
        let Some(network) = &self.network else { return };
        let painter = ui.painter().with_clip_rect(rect);
        let [x, y, z, w] = matrix.transpose().to_cols_array_2d().map(Vec4::from);
        let planes = [w + x, w - x, w + y, w - y, z, w - z];
        let visible = |min: Vec3, max: Vec3| {
            let center = (min + max) * 0.5;
            let extent = (max - min) * 0.5;
            planes.iter().all(|plane| {
                let normal = plane.truncate();
                normal.dot(center) + plane.w + normal.abs().dot(extent) >= 0.
            })
        };
        let mut visible_ids = HashSet::new();
        let mut lanes = network
            .lanes_with_bounds()
            .filter_map(|(lane, min, max)| visible(min, max).then_some(lane))
            .collect::<Vec<_>>();
        lanes.sort_by_key(|lane| self.selected_lanes.contains(&lane.id));
        for lane in lanes {
            visible_ids.insert(lane.id);
            let selected = self.selected_lanes.contains(&lane.id);
            let stroke = if selected {
                Stroke::new(3., ROUTE)
            } else {
                Stroke::new(1.5, LANE)
            };
            let mut label = None;
            for pair in lane.points.windows(2) {
                if let Some([from, to]) = segment(matrix, rect, pair[0], pair[1]) {
                    painter.line_segment([from, to], stroke);
                    let center = from.lerp(to, 0.5);
                    let length = from.distance(to);
                    if length >= 12.
                        && rect.contains(center)
                        && label.is_none_or(|(_, _, longest)| length > longest)
                    {
                        label = Some((center, (to - from) / length, length));
                    }
                }
            }
            if let Some((center, direction, _)) = label {
                let tail = center - direction * 7.;
                let cross = direction.rot90() * 4.;
                painter.line_segment([tail + cross, center], stroke);
                painter.line_segment([tail - cross, center], stroke);
                painter.text(
                    center + cross * 2.,
                    egui::Align2::CENTER_CENTER,
                    lane.id,
                    egui::FontId::monospace(10.),
                    stroke.color,
                );
            }
        }
        for link in &network.data().connections {
            if !visible_ids.contains(&link.from_lane) && !visible_ids.contains(&link.to_lane) {
                continue;
            }
            let (Some(from), Some(to)) = (network.lane(link.from_lane), network.lane(link.to_lane))
            else {
                continue;
            };
            let entry = connection_anchor(from.points.iter().rev());
            let exit = connection_anchor(to.points.iter());
            if let Some(points) = segment(matrix, rect, entry, exit) {
                painter.line_segment(points, Stroke::new(1., LINK));
            }
        }
        for node in &network.data().nodes {
            let clip = matrix * Vec3::from(node.position).extend(1.);
            if clip.w > 0. && clip.z >= 0. && clip.z <= clip.w {
                let position = screen(clip, rect);
                if rect.contains(position) {
                    painter.circle_filled(position, 3., NODE);
                }
            }
        }
    }
}

fn parse_ids(text: &str, kind: &str) -> Result<BTreeSet<u16>, String> {
    if text.trim().is_empty() {
        return Ok(BTreeSet::new());
    }
    text.split(',')
        .map(|token| {
            let token = token.trim();
            token
                .parse()
                .map_err(|_| format!("Invalid {kind} ID {token:?}"))
        })
        .collect()
}

const NODE: Color32 = Color32::WHITE;
const LANE: Color32 = Color32::from_rgb(83, 220, 235);
const LINK: Color32 = Color32::from_rgb(243, 139, 211);
const ROUTE: Color32 = Color32::GOLD;

// Move inside each lane so a turn is visible when both lane ends share a point.
fn connection_anchor<'a>(mut points: impl Iterator<Item = &'a [f32; 3]>) -> [f32; 3] {
    let end = Vec3::from(*points.next().unwrap()).as_dvec3();
    for &point in points {
        let point = Vec3::from(point).as_dvec3();
        let distance = point.distance(end);
        if distance > 0. {
            return end
                .lerp(point, (3. / distance).min(0.5))
                .as_vec3()
                .to_array();
        }
    }
    end.as_vec3().to_array()
}

fn screen(clip: Vec4, rect: Rect) -> Pos2 {
    let ndc = clip / clip.w;
    egui::pos2(
        rect.left() + (ndc.x + 1.) * 0.5 * rect.width(),
        rect.top() + (1. - ndc.y) * 0.5 * rect.height(),
    )
}

pub(super) fn segment(matrix: Mat4, rect: Rect, from: [f32; 3], to: [f32; 3]) -> Option<[Pos2; 2]> {
    let a = matrix * Vec3::from(from).extend(1.);
    let b = matrix * Vec3::from(to).extend(1.);
    if !a.is_finite() || !b.is_finite() {
        return None;
    }
    let planes = |p: Vec4| [p.w + p.x, p.w - p.x, p.w + p.y, p.w - p.y, p.z, p.w - p.z];
    let (mut first, mut last) = (0.0_f32, 1.0_f32);
    for (start, end) in planes(a).into_iter().zip(planes(b)) {
        if start < 0. && end < 0. {
            return None;
        }
        if start < 0. {
            first = first.max(start / (start - end));
        } else if end < 0. {
            last = last.min(start / (start - end));
        }
    }
    let start = a.lerp(b, first);
    let end = a.lerp(b, last);
    (first <= last && start.w > 0. && end.w > 0.).then(|| [screen(start, rect), screen(end, rect)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clips_lines_that_enter_or_pass_through_the_viewport() {
        let rect = Rect::from_min_max(Pos2::ZERO, Pos2::new(100., 100.));
        assert_eq!(
            segment(Mat4::IDENTITY, rect, [-2., 0., 0.5], [2., 0., 0.5]),
            Some([Pos2::new(0., 50.), Pos2::new(100., 50.)])
        );
        assert_eq!(
            segment(Mat4::IDENTITY, rect, [-1., 0., -0.5], [1., 0., 0.5]),
            Some([Pos2::new(50., 50.), Pos2::new(100., 50.)])
        );
        assert!(segment(Mat4::IDENTITY, rect, [0., 0., -1.], [0., 0., -2.]).is_none());
    }

    #[test]
    fn shared_lane_ends_leave_room_to_draw_the_connection() {
        let incoming = [[-7., 0., 0.], [0., 0., 0.], [0., 0., 0.]];
        let outgoing = [[0., 0., 0.], [0., 0., 4.]];
        assert_eq!(connection_anchor(incoming.iter().rev()), [-3., 0., 0.]);
        assert_eq!(connection_anchor(outgoing.iter()), [0., 0., 2.]);
    }

    #[test]
    fn enabled_overlay_paints_the_routed_lane_and_turn() {
        let data = serde_json::from_str(
            r#"{
              "nodes": [
                {"id": 1, "position": [-0.5, 0, 0.5]},
                {"id": 2, "position": [0, 0, 0.5]},
                {"id": 3, "position": [0, 0.5, 0.5]}
              ],
              "lanes": [
                {"id": 10, "from": 1, "to": 2, "sector": 1, "points": [[-0.5, 0, 0.5], [0, 0, 0.5]]},
                {"id": 20, "from": 2, "to": 3, "sector": 2, "points": [[0, 0, 0.5], [0, 0.5, 0.5]]}
              ],
              "connections": [{"from_lane": 10, "to_lane": 20}]
            }"#,
        )
        .unwrap();
        let network = Network::new(data).unwrap();
        let route = network.route(10, 20, |_, _, length| Some(length)).unwrap();
        let mut overlay = Overlay {
            network: Some(network),
            selected_lanes: route.lanes.into_iter().collect(),
            ..Default::default()
        };
        let context = egui::Context::default();
        let rect = Rect::from_min_max(Pos2::ZERO, Pos2::new(320., 240.));
        let render = |overlay: &Overlay| {
            context.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    overlay.paint(ui, rect, Mat4::IDENTITY);
                });
            })
        };
        let strokes = |output: egui::FullOutput| {
            output
                .shapes
                .into_iter()
                .filter_map(|shape| match shape.shape {
                    egui::Shape::LineSegment { stroke, .. } => Some(stroke.color),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        assert!(strokes(render(&overlay)).is_empty());
        overlay.enabled = true;
        let strokes = strokes(render(&overlay));
        assert!(strokes.contains(&ROUTE));
        assert!(strokes.contains(&LINK));
    }
}
