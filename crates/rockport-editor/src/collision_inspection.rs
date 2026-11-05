//! Screen-space diagnostic overlays; never used as collision inputs.
use egui::{Color32, Stroke};
use glam::{Mat4, Vec3};
use rockport_runtime::collision_inspection::CollisionInspection;

pub struct Inspector {
    pub enabled: bool,
    pub geometry: bool,
    pub contacts: bool,
    pub impulses: bool,
    pub bounds: bool,
    pub radius: f32,
    pub snapshot: CollisionInspection,
    selected_contact: usize,
}

impl Default for Inspector {
    fn default() -> Self {
        Self {
            enabled: false,
            geometry: true,
            contacts: true,
            impulses: true,
            bounds: false,
            radius: 20.,
            snapshot: Default::default(),
            selected_contact: 0,
        }
    }
}

impl Inspector {
    pub fn for_capture(snapshot: CollisionInspection) -> Self {
        Self {
            enabled: true,
            snapshot,
            ..Self::default()
        }
    }
    pub fn panel(&mut self, ctx: &egui::Context, playing: bool) {
        if !self.enabled {
            return;
        }
        egui::Window::new("Static collision inspection")
            .default_width(420.)
            .default_height(560.)
            .vscroll(true)
            .resizable(true)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut self.geometry, "Geometry");
                    ui.checkbox(&mut self.contacts, "Contacts / normals");
                    ui.checkbox(&mut self.impulses, "Impulses");
                    ui.checkbox(&mut self.bounds, "Bounds / wall volumes");
                });
                ui.add(egui::Slider::new(&mut self.radius, 2.0..=80.0).text("Radius (m)"));
                ui.label(if playing { "Query centered on Play vehicle; Pause freezes contact state." } else { "Query centered on Edit camera; simulation is stopped." });
                ui.label("Orange: original wall rectangles. Cyan: near-horizontal original strips; blue: steep strips. Magenta: BMW parent bounds for reference. Green: original wall-query primitives.");
                ui.label("Wireframes are drawn through surfaces (no depth test).");
                if self.impulses {ui.label("Impulse arrows: red per contact, white net (10,000 N·s per metre); violet angular-impulse axis (10,000 N·m·s per metre).");}
                ui.label(format!("Nearby {} · drawn {} · inspection query {} µs", self.snapshot.total_nearby_triangles, self.snapshot.triangles.len(), self.snapshot.query_microseconds));
                ui.label(format!("Contacts in last physics tick: {}", self.snapshot.contacts.len()));
                if let Some(com) = self.snapshot.world_com {
                    ui.monospace(format!("COM [{:.4}, {:.4}, {:.4}] m\nyaw {:.5} rad · yaw rate {:.5} rad/s\nnet impulse {:?} N·s\nnet angular impulse {:?} N·m·s",com.x,com.y,com.z,self.snapshot.yaw_radians.unwrap_or_default(),self.snapshot.angular_velocity.map_or(0.,|v|v.y),self.snapshot.net_impulse,self.snapshot.net_angular_impulse));
                }
                if let Some(wheels) = &self.snapshot.wheels {
                    ui.collapsing("Wheel ground / suspension", |ui| {
                        for (index,w) in wheels.iter().enumerate() {
                            ui.monospace(format!("wheel {index}: grounded {} · fresh {:?}\ncompression {:.4} m · load {:.1} N · material {:?}", w.grounded,w.query_valid,w.compression_m,w.normal_load_n,w.surface_material_id.map(|m|format!("0x{m:08x}"))));
                        }
                    });
                }
                if !self.snapshot.contacts.is_empty() {
                    self.selected_contact = self.selected_contact.min(self.snapshot.contacts.len() - 1);
                    egui::ComboBox::from_id_source("collision-contact")
                        .selected_text(format!("Contact {}", self.selected_contact))
                        .show_ui(ui, |ui| {
                            for index in 0..self.snapshot.contacts.len() {
                                ui.selectable_value(&mut self.selected_contact, index, format!("Contact {index}"));
                            }
                        });
                    let c = &self.snapshot.contacts[self.selected_contact];
                    ui.label(if c.triangle_id & 0x8000_0000 != 0 { "Source: original wall rectangle" } else { "Source: original triangle strip" });
                    if let Some(owner) = c.owner {
                        ui.monospace(format!("Document entity {}",uuid::Uuid::from_bytes(owner)));
                    }
                    ui.monospace(format!("sector {} · resource {} · triangle {}\nmaterial 0x{:08x}\npoint {:?}\nnormal {:?}\npenetration {:.6} m\nrelative velocity {:?}\nnormal impulse {:.4} N·s\ntangent impulse {:?}",c.sector,c.resource,c.triangle_id,c.material,c.point,c.normal,c.penetration,c.relative_velocity,c.normal_impulse,c.tangent_impulse));
                    ui.monospace(format!("first solve COM {:?}\nangular impulse {:?} N·m·s\nposition correction {:?} m · iterations {}",c.center_of_mass,c.angular_impulse,c.position_correction,c.solver_iterations));
                    ui.monospace(format!("linear impulse {:?} N·s\npredicted-contact gap {:.6} m · normal velocity target {:.6} m/s",c.linear_impulse,c.separation,c.normal_velocity_target));
                    if c.separation>0. {ui.label("Positive gap: predicted future contact; not penetration. No friction is applied while separated.");}
                }
                ui.collapsing("Nearby resource / material inventory", |ui| {
                    let mut inventory = std::collections::BTreeMap::new();
                    for t in &self.snapshot.triangles {
                        *inventory.entry((t.sector, t.resource, t.material)).or_insert(0usize) += 1;
                    }
                    egui::ScrollArea::vertical().max_height(160.).show(ui, |ui| {
                        for ((sector, resource, material), count) in inventory {
                            ui.monospace(format!("S{sector} R{resource} M{material:08x}: {count} faces"));
                        }
                    });
                });
                ui.label("Debug toggles do not enable, disable, or modify physical collision.");
            });
    }

    pub fn paint(&self, ui: &egui::Ui, matrix: Mat4, rect: egui::Rect) {
        if !self.enabled {
            return;
        }
        let painter = ui.painter().with_clip_rect(rect);
        let line = |a: Vec3, b: Vec3, color, width| {
            if let (Some(a), Some(b)) = (
                crate::gizmo::project(matrix, rect, a),
                crate::gizmo::project(matrix, rect, b),
            ) {
                painter.line_segment([a, b], Stroke::new(width, color));
            }
        };
        if self.geometry || self.bounds {
            for source in &self.snapshot.triangles {
                let t = source.triangle;
                let normal = (t.b - t.a).cross(t.c - t.a).normalize_or_zero();
                let color = if source.triangle_id & 0x8000_0000 != 0 {
                    Color32::from_rgb(255, 155, 40)
                } else if normal.y.abs() >= 0.6 {
                    Color32::from_rgb(50, 200, 220)
                } else {
                    Color32::from_rgb(100, 140, 255)
                };
                if self.geometry {
                    for (a, b) in [(t.a, t.b), (t.b, t.c), (t.c, t.a)] {
                        line(a, b, color, 1.);
                    }
                }
                if self.bounds {
                    let low = t.a.min(t.b).min(t.c);
                    let high = t.a.max(t.b).max(t.c);
                    for (a, b) in bounds_edges(low, high) {
                        line(a, b, Color32::from_gray(140), 0.6);
                    }
                }
            }
        }
        if self.bounds {
            if let Some(corners) = self.snapshot.chassis_bounds {
                for (a, b) in BOX_EDGES {
                    line(corners[a], corners[b], Color32::from_rgb(255, 60, 220), 2.);
                }
            }
            for primitive in &self.snapshot.wall_primitives {
                match *primitive {
                    rockport_runtime::collision_inspection::Primitive::Box {
                        center,
                        rotation,
                        half,
                    } => {
                        let corners: [Vec3; 8] = std::array::from_fn(|i| {
                            center
                                + rotation
                                    * (half
                                        * Vec3::new(
                                            if i & 1 == 0 { -1. } else { 1. },
                                            if i & 2 == 0 { -1. } else { 1. },
                                            if i & 4 == 0 { -1. } else { 1. },
                                        ))
                        });
                        for (a, b) in BOX_EDGES {
                            line(corners[a], corners[b], Color32::GREEN, 1.5);
                        }
                    }
                    rockport_runtime::collision_inspection::Primitive::Sphere {
                        center,
                        radius,
                    } => {
                        for (u, v) in [(Vec3::X, Vec3::Y), (Vec3::Y, Vec3::Z), (Vec3::Z, Vec3::X)] {
                            for index in 0..32 {
                                let point = |i: usize| {
                                    let angle = i as f32 * std::f32::consts::TAU / 32.;
                                    center + (u * angle.cos() + v * angle.sin()) * radius
                                };
                                line(point(index), point(index + 1), Color32::GREEN, 1.5);
                            }
                        }
                    }
                }
            }
        }
        if self.contacts {
            if let Some(com) = self.snapshot.world_com {
                if let Some(p) = crate::gizmo::project(matrix, rect, com) {
                    painter.circle_stroke(p, 6., Stroke::new(2., Color32::WHITE));
                    painter.text(
                        p + egui::vec2(8., 0.),
                        egui::Align2::LEFT_CENTER,
                        "COM",
                        egui::FontId::monospace(11.),
                        Color32::WHITE,
                    );
                }
            }
            for (index, c) in self.snapshot.contacts.iter().enumerate() {
                let color = if index == self.selected_contact {
                    Color32::YELLOW
                } else {
                    Color32::LIGHT_GREEN
                };
                if let Some(p) = crate::gizmo::project(matrix, rect, c.point) {
                    painter.circle_filled(p, 4., color);
                    painter.text(
                        p + egui::vec2(6., -5.),
                        egui::Align2::LEFT_BOTTOM,
                        if c.separation > 0. {
                            format!("#{index} predicted gap {:.3} m", c.separation)
                        } else {
                            format!("#{index} depth {:.3} m", c.penetration)
                        },
                        egui::FontId::monospace(11.),
                        color,
                    );
                }
                line(c.point, c.point + c.normal, color, 2.);
                if c.separation > 0. {
                    line(
                        c.point,
                        c.point - c.normal * c.separation,
                        Color32::from_rgb(255, 155, 40),
                        2.,
                    );
                }
                line(
                    c.point,
                    c.point - c.normal * c.penetration,
                    Color32::RED,
                    3.,
                );
            }
        }
        if self.impulses {
            for c in &self.snapshot.contacts {
                let impulse = c.linear_impulse;
                line(c.point, c.point + impulse / 10_000., Color32::RED, 2.5);
            }
            if let Some(com) = self.snapshot.world_com {
                line(
                    com,
                    com + self.snapshot.net_impulse / 10_000.,
                    Color32::WHITE,
                    3.,
                );
                line(
                    com,
                    com + self.snapshot.net_angular_impulse / 10_000.,
                    Color32::from_rgb(210, 100, 255),
                    3.,
                );
            }
        }
    }
}

fn bounds_edges(low: Vec3, high: Vec3) -> [(Vec3, Vec3); 12] {
    let corners: [Vec3; 8] = std::array::from_fn(|i| {
        Vec3::new(
            if i & 1 == 0 { low.x } else { high.x },
            if i & 2 == 0 { low.y } else { high.y },
            if i & 4 == 0 { low.z } else { high.z },
        )
    });
    BOX_EDGES.map(|(a, b)| (corners[a], corners[b]))
}

const BOX_EDGES: [(usize, usize); 12] = [
    (0, 1),
    (2, 3),
    (4, 5),
    (6, 7),
    (0, 2),
    (1, 3),
    (4, 6),
    (5, 7),
    (0, 4),
    (1, 5),
    (2, 6),
    (3, 7),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn debug_bounds_connect_only_box_edges() {
        let edges = bounds_edges(Vec3::ZERO, Vec3::ONE);
        assert_eq!(edges.len(), 12);
        for (a, b) in edges {
            assert_eq!(a.distance_squared(b), 1.);
        }
    }
}
