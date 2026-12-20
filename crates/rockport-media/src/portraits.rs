//! Installed rival portraits shared between the editor and the player.
use super::decoder::bounded;
use egui::{ColorImage, Context, TextureHandle, TextureId, TextureOptions};
use nfsmw_formats::{plain_tpk, texture::Limits};
use std::{
    fs::File,
    path::{Path, PathBuf},
};

const LIMITS: Limits = Limits {
    max_input: 32 * 1024 * 1024,
    max_decoded_total: 4 * 1024 * 1024,
    max_entries: 4096,
};

/// Texture handles belong to a single egui context. Each portrait, including
/// a failed lookup, is resolved at most once. Other art in the pack stays packed.
pub struct Portraits {
    path: PathBuf,
    pack: Option<Result<Vec<u8>, String>>,
    textures: [Option<Result<TextureHandle, String>>; 15],
}

impl Portraits {
    pub fn new(root: &Path) -> Self {
        Self {
            path: root.join("GLOBAL/RIVALS.BIN"),
            pack: None,
            textures: Default::default(),
        }
    }

    fn texture(&mut self, ctx: &Context, n: u8) -> Result<TextureId, &str> {
        let slot = n
            .checked_sub(1)
            .and_then(|i| self.textures.get_mut(usize::from(i)))
            .ok_or("Invalid rival")?;
        slot.get_or_insert_with(|| {
            let pack = self.pack.get_or_insert_with(|| {
                let file = File::open(&self.path).map_err(|e| e.to_string())?;
                bounded(file, LIMITS.max_input)
            });
            let bytes = pack.as_ref().map_err(Clone::clone)?;
            let name = format!("RIVAL_{n:02}");
            let hash = name
                .bytes()
                .fold(u32::MAX, |h, c| h.wrapping_mul(33).wrapping_add(c.into()));
            let t = plain_tpk::parse_compressed_selected(bytes, &[hash], LIMITS)
                .map_err(|e| e.to_string())?
                .into_iter()
                .find(|t| t.name == name)
                .ok_or("Missing portrait")?;
            let size = [usize::from(t.width), usize::from(t.height)];
            if size.iter().any(|&d| d > ctx.input(|i| i.max_texture_side)) {
                return Err("Oversized portrait".into());
            }
            let pixels = ColorImage::from_rgba_unmultiplied(size, &t.rgba);
            Ok(ctx.load_texture(name, pixels, TextureOptions::LINEAR))
        })
        .as_ref()
        .map(TextureHandle::id)
        .map_err(String::as_str)
    }

    pub fn get(&mut self, ctx: &Context, n: u8) -> Option<TextureId> {
        self.texture(ctx, n).ok()
    }

    pub fn show(&mut self, ui: &mut egui::Ui, n: u8) {
        match self.texture(ui.ctx(), n) {
            Ok(id) => {
                ui.image((id, egui::vec2(126., 126.)));
            }
            Err(error) => {
                ui.small(error);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_or_invalid_portrait_is_safe() {
        let mut portraits = Portraits::new(Path::new("missing"));
        let ctx = Context::default();
        assert!(portraits.get(&ctx, 0).is_none());
        assert!(portraits.get(&ctx, 16).is_none());
        assert!(portraits.pack.is_none());
        assert!(portraits.get(&ctx, 1).is_none());
        assert!(portraits.get(&ctx, 1).is_none());
    }

    #[test]
    #[ignore = "requires installed rival art"]
    fn installed_rivals_reuse_texture_ids() -> Result<(), String> {
        let root = std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?;
        let mut portraits = Portraits::new(Path::new(&root));
        let ctx = Context::default();
        let mut ids = Vec::new();
        for n in 1..=15 {
            let id = portraits.texture(&ctx, n)?;
            assert!(!ids.contains(&id));
            ids.push(id);
        }
        for (i, id) in ids.iter().enumerate() {
            assert_eq!(portraits.get(&ctx, (i + 1) as u8), Some(*id));
        }
        Ok(())
    }
}
