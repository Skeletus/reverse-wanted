//! Dial previews use the current ride's engine and the same three textures
//! as the live instrument cluster. No HUD or vehicle upload is needed.
use super::{visual_choices, Book, Preview, Profile};
use egui::{epaint::Mesh, pos2, vec2, Color32, Context, Painter, Rect, TextureHandle};
use rockport_runtime::garage::Instruments;
use std::{collections::BTreeMap, path::Path};

#[derive(Default)]
pub struct Gauges {
    ride: Option<Preview>,
    rpm: Option<Instruments>,
    faces: BTreeMap<u32, Option<[TextureHandle; 3]>>,
}

impl Gauges {
    fn selected(
        &mut self,
        ctx: &Context,
        root: &Path,
        book: &Book,
        profile: &Profile,
        index: usize,
    ) -> Option<&[TextureHandle; 3]> {
        let ride = profile.current()?;
        let car = book.cars.iter().find(|c| c.model == ride.model)?;
        let key = visual_choices(profile, car, "hud").nth(index)?.0.key;
        let car_key = Preview::ride(ride);
        if self.ride.as_ref() != Some(&car_key) {
            self.faces.clear();
            self.rpm = Instruments::new(root, ride).ok();
            self.ride = Some(car_key);
        }
        // There are only ten validated instrument keys for one vehicle.
        self.faces
            .entry(key)
            .or_insert_with(|| {
                let layers = self.rpm.as_ref()?.layers(root, key).ok()?;
                Some(layers.map(|t| {
                    let size = [t.width as usize, t.height as usize];
                    let image = egui::ColorImage::from_rgba_unmultiplied(size, &t.rgba);
                    ctx.load_texture("Garage instruments", image, egui::TextureOptions::LINEAR)
                }))
            })
            .as_ref()
    }

    pub fn draw(
        &mut self,
        painter: &Painter,
        root: &Path,
        book: &Book,
        p: &Profile,
        index: usize,
        area: Rect,
    ) {
        let Some([fill, lines, needle]) = self.selected(painter.ctx(), root, book, p, index) else {
            return;
        };
        // Installed HUD_SingleRace group 35713 uses a shared 140-unit backing,
        // a slightly raised scale and a 32 x 128 needle at 66 degrees at rest.
        let unit = area.width().min(area.height()) / 140.;
        let center = area.center();
        let uv = Rect::from_min_max(pos2(0., 0.), pos2(1., 1.));
        painter.image(fill.id(), area, uv, Color32::from_rgb(255, 195, 115));
        let scale = Rect::from_center_size(center - vec2(0., 2. * unit), vec2(133., 128.) * unit);
        painter.image(lines.id(), scale, uv, Color32::from_white_alpha(230));
        let pivot = center - vec2(0., unit);
        let mut mesh = Mesh::with_texture(needle.id());
        let rect = Rect::from_center_size(pivot, vec2(32., 128.) * unit);
        mesh.add_rect_with_uv(rect, uv, Color32::from_rgb(255, 174, 64));
        mesh.rotate(egui::emath::Rot2::from_angle(66_f32.to_radians()), pivot);
        painter.add(mesh);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires installed gauge artwork"]
    fn installed_instruments_show_all_ten_styles() -> Result<(), String> {
        let root = super::super::tests::root();
        let book = Book::load(&root)?;
        let mut p = Profile::fixture(&book, rockport_runtime::career::Stage::Open, 15)?;
        p.parts.push("hud".into());
        let ctx = Context::default();
        let mut gauges = Gauges::default();
        for i in 0..10 {
            let [back, scale, needle] = gauges
                .selected(&ctx, &root, &book, &p, i)
                .ok_or("No dial")?;
            assert_eq!(back.size(), [128, 128]);
            assert_eq!(scale.size(), [128, 128]);
            assert_eq!(needle.size(), [32, 128]);
        }
        assert_eq!(gauges.faces.len(), 10);
        Ok(())
    }
}
