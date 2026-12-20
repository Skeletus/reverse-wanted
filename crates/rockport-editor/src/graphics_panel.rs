use nfsmw_render::{
    graphics::{GraphicsSettings, Quality},
    ColorGrading, Renderer,
};

use rockport_runtime::environment::Environment;
use std::path::Path;

pub struct EnvironmentPreference {
    launch_mode: Environment,
    saved: Environment,
    error: Option<String>,
}

impl EnvironmentPreference {
    pub fn launch(mode: Option<Environment>) -> Result<Self, &'static str> {
        Ok(Self {
            launch_mode: Environment::launch(mode)?,
            saved: Environment::saved(),
            error: None,
        })
    }

    fn show(&mut self, ui: &mut egui::Ui, root: &Path) {
        let active = if nfsmw_render::environment_enabled() {
            "Remastered"
        } else {
            "Current"
        };
        ui.strong(format!("Environment · {active}"));
        ui.small(format!("Launch mode — {}", self.launch_mode.name()));
        ui.label("Default for the next editor or game launch");
        let mut selected = self.saved;
        ui.horizontal(|ui| {
            ui.selectable_value(&mut selected, Environment::Auto, "Auto")
                .on_hover_text("Use the remaster when a validated local pack is installed.");
            ui.selectable_value(&mut selected, Environment::Current, "Current");
            ui.selectable_value(&mut selected, Environment::Remastered, "Remastered");
        });
        if selected != self.saved {
            match selected.save(root) {
                Ok(()) => {
                    self.saved = selected;
                    self.error = None;
                }
                Err(e) => self.error = Some(e),
            }
        }
        ui.small("Launch arguments and ROCKPORT_ENVIRONMENT take priority.");
        if let Some(e) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, format!("Could not save mode · {e}"));
        }
    }
}

fn color_grading(ui: &mut egui::Ui, settings: &mut GraphicsSettings) -> bool {
    let mut changed = false;
    ui.strong("Color grading");
    ui.horizontal_wrapped(|ui| {
        for preset in ColorGrading::ALL {
            changed |= ui
                .selectable_value(&mut settings.color_grading, preset, preset.label())
                .changed();
        }
    });
    let mut percent = (settings.grading_intensity * 100.).round() as u8;
    if ui
        .add_enabled(
            settings.color_grading != ColorGrading::Modern,
            egui::Slider::new(&mut percent, 0..=100)
                .suffix("%")
                .text("Intensity"),
        )
        .on_disabled_hover_text("Select a 2005 preset to adjust its intensity.")
        .changed()
    {
        settings.grading_intensity = f32::from(percent) / 100.;
        changed = true;
    }
    changed
}

pub fn show(
    ctx: &egui::Context,
    open: &mut bool,
    renderer: &Renderer,
    environment: &mut EnvironmentPreference,
    root: &Path,
) {
    egui::Window::new("Graphics")
        .open(open)
        .resizable(false)
        .vscroll(true)
        .show(ctx, |ui| {
            let mut s = renderer.graphics();
            let mut changed = false;
            ui.horizontal(|ui| {
                for (quality, label) in [
                    (Quality::Low, "Low"),
                    (Quality::Balanced, "Balanced"),
                    (Quality::High, "High"),
                ] {
                    changed |= ui
                        .selectable_value(&mut s.quality, quality, label)
                        .changed();
                }
            });
            ui.separator();
            environment.show(ui, root);
            ui.separator();
            changed |= color_grading(ui, &mut s);
            ui.separator();
            ui.strong("Weather");
            let sample = renderer.weather_sample();
            let w = &mut s.weather;
            ui.horizontal(|ui| {
                for (label, target) in [
                    ("Auto", None),
                    ("Dry", Some(0.)),
                    ("Light", Some(0.2)),
                    ("Moderate", Some(0.5)),
                    ("Heavy", Some(1.)),
                ] {
                    changed |= ui.selectable_value(&mut w.rain, target, label).changed();
                }
            });
            let mut target = w.rain.unwrap_or(sample.intensity);
            if ui.add(egui::Slider::new(&mut target, 0.0..=1.0).text("Rain target")).changed() {
                w.rain = Some(target);
                changed = true;
            }
            changed |= ui.add(egui::Slider::new(&mut w.transition_seconds, 0.0..=90.0)
                .suffix(" s").text("Rain transition")).on_hover_text(
                    "Time to reach 99% of the target. Clouds follow more slowly. Set to zero for immediate changes."
                ).changed();
            changed |= ui.add(egui::Slider::new(&mut w.wind_mps, 0.0..=20.0)
                .suffix(" m/s").text("Rain wind")).changed();
            changed |= ui.add(egui::Slider::new(&mut w.wind_degrees, 0.0..=359.9)
                .suffix("°").text("Wind direction")).changed();
            changed |= ui.checkbox(&mut w.lock_wetness, "Hold surface wetness").changed();
            changed |= ui.add(egui::Slider::new(&mut s.wetness, 0.0..=1.0)
                .text(if w.lock_wetness { "Wetness" } else { "Minimum wetness" })).changed();
            ui.small(format!("Rain {:.0}%   Local wetness {:.0}%   {}",
                sample.intensity * 100., sample.wetness * 100.,
                if sample.exposure > 0.5 { "Open sky" } else { "Under cover" }));
            for (label, value) in [
                ("Rain", &mut w.rain_quality),
                ("Wet reflections", &mut w.reflection_quality),
                ("Spray & impacts", &mut w.particle_quality),
            ] {
                ui.horizontal(|ui| {
                    for (q, name) in [(Quality::Low, "Low"), (Quality::Balanced, "Balanced"), (Quality::High, "High")] {
                        changed |= ui.selectable_value(value, q, name).changed();
                    }
                    ui.label(label);
                });
            }
            ui.separator();
            ui.strong("Time of day");
            ui.horizontal(|ui| {
                for (hour, label) in [
                    (6.25, "Dawn"),
                    (12., "Noon"),
                    (17.65, "Sunset"),
                    (23., "Night"),
                ] {
                    if ui.button(label).clicked() {
                        s.hour = hour;
                        changed = true;
                    }
                }
            });
            changed |= ui
                .add(
                    egui::Slider::new(&mut s.hour, 0.0..=23.99)
                        .custom_formatter(|h, _| {
                            let m = (h * 60.) as u32;
                            format!("{:02}:{:02}", m / 60, m % 60)
                        })
                        .text("Local time"),
                )
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut s.sun_offset_degrees, -180.0..=180.0)
                    .suffix("°")
                    .text("Sun direction offset"))
                .on_hover_text("Rotate sunlight and shadows without changing the time of day.")
                .changed();
            let mut running = s.cycle_minutes > 0.;
            if ui.checkbox(&mut running, "Run day/night cycle").changed() {
                s.cycle_minutes = if running { 30. } else { 0. };
                changed = true;
            }
            if running {
                changed |= ui
                    .add(
                        egui::Slider::new(&mut s.cycle_minutes, 1.0..=120.).text("Minutes per day"),
                    )
                    .changed();
            }
            ui.separator();
            ui.strong("Lighting");
            changed |= ui
                .add(
                    egui::Slider::new(&mut s.lighting_distance, GraphicsSettings::LIGHTING_RANGE)
                        .suffix(" m")
                        .text("Lighting draw distance"),
                )
                .changed();
            ui.add_enabled_ui(s.quality != Quality::Low, |ui| {
                changed |= ui
                    .add(
                        egui::Slider::new(&mut s.shadow_distance, GraphicsSettings::SHADOW_RANGE)
                            .suffix(" m")
                            .text("Shadow draw distance"),
                    )
                    .changed();
            });
            for (label, value, max) in [
                ("Sunlight", &mut s.sun, 3.),
                ("Ambient", &mut s.ambient, 3.),
                ("Exposure", &mut s.exposure, 2.5),
                ("Reflections", &mut s.reflections, 2.),
            ] {
                changed |= ui
                    .add(egui::Slider::new(value, 0.0..=max).text(label))
                    .changed();
            }
            ui.add_enabled_ui(s.quality != Quality::Low, |ui| {
                changed |= ui
                    .add(egui::Slider::new(&mut s.occlusion, 0.0..=1.5).text("Ambient occlusion"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut s.bloom, 0.0..=0.5).text("Bloom"))
                    .changed();
            });
            changed |= ui
                .checkbox(&mut s.headlights, "Keep headlights on in daylight")
                .changed();
            ui.separator();
            ui.strong("Vegetation");
            changed |= ui
                .add(
                    egui::Slider::new(&mut s.vegetation_density, 0.0..=2.0)
                        .text("Ground cover density"),
                )
                .changed();
            changed |= ui
                .add(egui::Slider::new(&mut s.wind_intensity, 0.0..=2.0).text("Wind intensity"))
                .changed();
            ui.separator();
            if ui.button("Restore defaults").clicked() {
                s = GraphicsSettings::default();
                changed = true;
            }
            if changed {
                renderer.set_graphics(s);
            }
        });
}

#[test]
fn grading_controls_preview_and_keep_the_selected_percentage() {
    use egui::{Event, Pos2};
    let context = egui::Context::default();
    let mut settings = GraphicsSettings::default();
    let mut frame = |events| {
        let output = context.run(
            egui::RawInput {
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::none())
                    .show(ctx, |ui| {
                        let mut preview = settings;
                        if color_grading(ui, &mut preview) {
                            settings = preview;
                        }
                    });
            },
        );
        (output, settings)
    };
    let (first, _) = frame(vec![]);
    let label = |name| {
        first
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == name => {
                    Some(text.pos + text.galley.size() * 0.5)
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("Missing {name}"))
    };
    let mut click = |pos: Pos2| {
        let button = |pressed| Event::PointerButton {
            pos,
            pressed,
            button: egui::PointerButton::Primary,
            modifiers: egui::Modifiers::NONE,
        };
        frame(vec![Event::PointerMoved(pos), button(true)]);
        frame(vec![button(false)]).1
    };
    let slider = |fraction| {
        egui::pos2(
            context.style().spacing.slider_width * fraction,
            label("Intensity").y,
        )
    };
    assert_eq!(click(slider(0.5)).grading_intensity, 1.);
    assert_eq!(
        click(label("Classic 2005")).color_grading,
        ColorGrading::Classic2005
    );
    assert_eq!(click(slider(0.5)).grading_intensity, 0.5);
    assert_eq!(click(label("Modern")).color_grading, ColorGrading::Modern);
    let selected = click(label("Remastered 2005"));
    assert_eq!(selected.color_grading, ColorGrading::Remastered2005);
    assert_eq!(selected.grading_intensity, 0.5);
    assert_eq!(click(slider(0.01)).grading_intensity, 0.);
    assert_eq!(click(slider(0.99)).grading_intensity, 1.);
}
