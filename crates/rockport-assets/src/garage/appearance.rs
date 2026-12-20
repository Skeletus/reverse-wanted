//! Join a PresetRide row to installed geometry and texture keys.
use super::{Result, Visual};
use crate::{
    bmw::{hash, vinyl},
    vehicles::word,
};
use nfsmw_formats::{chunk::Chunks, event_barriers::races::Preset};
use nfsmw_render::Texture;
use std::path::Path;

pub(crate) struct Appearance {
    pub body: String,
    pub hood_key: u32,
    pub paint: Option<Texture>,
    pub coat: Option<Texture>,
    pub extras: Vec<Accessory>,
}

pub(crate) struct Accessory {
    pub bytes: Vec<u8>,
    pub mount: &'static str,
    pub key: u32,
}

impl Accessory {
    pub fn solid(&self) -> Result<nfsmw_formats::geometry::Solid<'_>> {
        nfsmw_formats::geometry::parse(&self.bytes)?
            .into_iter()
            .find(|s| {
                s.name
                    .strip_suffix("_A")
                    .is_some_and(|base| hash(base) == self.key)
            })
            .ok_or_else(|| format!("missing {} geometry {:08x}", self.mount, self.key).into())
    }
}

fn payload(bytes: &[u8], id: u32) -> Result<&[u8]> {
    let mut result = None;
    for chunk in Chunks::new(bytes) {
        let chunk = chunk?;
        if chunk.id == id && result.replace(chunk.payload).is_some() {
            return Err("duplicate preset part table".into());
        }
    }
    result.ok_or_else(|| "missing preset part table".into())
}

fn half(bytes: &[u8], at: usize) -> Result<usize> {
    let pair = bytes.get(at..at + 2).ok_or("invalid car part index")?;
    Ok(u16::from_le_bytes(pair.try_into()?).into())
}

fn label(labels: &[u8], row: &[u8]) -> Result<String> {
    let at = half(row, 8)? * 4;
    let tail = labels.get(at..).ok_or("invalid car part label")?;
    let n = tail
        .iter()
        .position(|&c| c == 0)
        .ok_or("unterminated car part label")?;
    // The carrier uses single-byte names, including the Ö in LÖWENHART.
    Ok(tail[..n].iter().copied().map(char::from).collect())
}

fn spoiler_family(model: &str) -> &'static str {
    match model {
        "GTI" | "A3" | "PUNTO" | "CLIO" => "HATCH",
        "997S" | "911GT2" | "911TURBO" | "CAYMANS" => "PORSCHES",
        "CARRERAGT" => "CARRERA",
        _ => "",
    }
}

pub(super) fn factory_color(global: &[u8], model: &str) -> Result<u32> {
    let records = payload(global, 0x34600)?;
    let rows = records
        .strip_prefix(&[0x11; 8])
        .ok_or("invalid car table alignment")?;
    if rows.len() % 208 != 0 {
        return Err("truncated car table".into());
    }
    let car = rows
        .chunks_exact(208)
        .find(|row| {
            let end = row[..16].iter().position(|&b| b == 0).unwrap_or(16);
            &row[..end] == model.as_bytes()
        })
        .ok_or("vehicle absent from car table")?;
    Ok(word(car, 204))
}

pub(super) fn options(root: &Path, global: &[u8], model: &str) -> Result<Vec<Visual>> {
    let car = root.join("CARS").join(model);
    let bytes = crate::vehicles::read(&car.join("GEOMETRY.BIN"))?;
    let vinyls =
        crate::vehicles::compressed_keys(&crate::vehicles::read(&car.join("VINYLS.BIN"))?)?;
    let solids =
        nfsmw_formats::geometry::parse_excluding(&bytes, Some(&format!("{model}_KIT00_DRIVER_A")))?;
    let kits: Vec<_> = (1..=5)
        .filter(|n| {
            let name = format!("{model}_KIT{n:02}_BODY_A");
            solids.iter().any(|s| s.name == name)
        })
        .map(|n| hash(&format!("{model}_BODY_KIT{n:02}")))
        .collect();
    let table = payload(global, 0x80034602)?;
    let rows = payload(table, 0x34604)?;
    let labels = payload(table, 0x34606)?;
    let stock = hash(&format!("{model}_KIT00_HOOD"));
    let tag = rows
        .chunks_exact(14)
        .find(|row| row[4] == 63 && word(row, 0) == stock)
        .ok_or("missing stock hood")?[7];
    let mut options = Vec::new();
    for row in rows.chunks_exact(14) {
        let level = row[5] >> 5;
        if level == 0 {
            continue;
        }
        let part = match row[4] {
            23 if kits.contains(&word(row, 0)) => "bodykit",
            44 => "spoiler",
            62 => "roofscoop",
            63 if row[7] == tag
                && solids
                    .iter()
                    .any(|solid| matches_hood(word(row, 0), solid.name)) =>
            {
                "hood"
            }
            67 => "rims",
            76 => "paint",
            79 => "vinyls",
            82 => "hud",
            _ => continue,
        };
        let name = label(labels, row)?;
        if part == "vinyls" {
            let stem = format!("{model}_{name}");
            if !vinyls.contains(&hash(&stem)) || !vinyls.contains(&hash(&format!("{stem}_MASK"))) {
                continue;
            }
        }
        if part == "spoiler" {
            let family = ["HATCH", "CARRERA", "PORSCHES"]
                .into_iter()
                .find(|&family| name.contains(family))
                .unwrap_or_default();
            if family != spoiler_family(model) {
                continue;
            }
        }
        options.push(Visual {
            part: part.into(),
            key: word(row, 0),
            name,
            level,
            price: 0,
        });
    }
    Ok(options)
}

impl Appearance {
    pub fn read(global: &[u8], directory: &Path, preset: &Preset) -> Result<Self> {
        let table = payload(global, 0x80034602)?;
        let rows = payload(table, 0x34604)?;
        let labels = payload(table, 0x34606)?;
        let list = payload(table, 0x3460c)?;
        let attributes = payload(table, 0x34605)?;
        let part = |key, slot| {
            rows.chunks_exact(14)
                .find(|row| row[4] == slot && word(row, 0) == key)
        };
        let kit: u8 = if preset.body == 0 {
            0
        } else {
            let body = part(preset.body, 23).ok_or("missing body kit")?;
            label(labels, body)?
                .strip_prefix("BODY_")
                .ok_or("invalid body kit")?
                .parse()?
        };
        let body = format!("KIT{kit:02}_BODY_A");
        let base = match part(preset.paint, 76) {
            Some(color) => Some(color),
            None => part(factory_color(global, &preset.model)?, 76),
        };
        let (paint, coat) = if let Some(row) = base {
            let start = half(row, 10)? * 2;
            let count = half(list, start)?;
            if count > 32 {
                return Err("invalid paint attribute count".into());
            }
            let mut rgb = [None; 3];
            for i in 1..=count {
                let at = half(list, start + i * 2)? * 8;
                let pair = attributes
                    .get(at..at + 8)
                    .ok_or("invalid paint reference")?;
                for (channel, name) in ["RED", "GREEN", "BLUE"].into_iter().enumerate() {
                    if word(pair, 0) == hash(name) {
                        rgb[channel] = Some(u8::try_from(word(pair, 4))?);
                    }
                }
            }
            let [Some(r), Some(g), Some(b)] = rgb else {
                return Err("incomplete paint RGB".into());
            };
            let coat = Texture {
                width: 1,
                height: 1,
                rgba: vec![r, g, b, 255].into(),
            };
            let paint = if let Some(design) = part(preset.vinyl, 79) {
                let name = format!("{}_{}", preset.model, label(labels, design)?);
                vinyl(
                    directory,
                    hash(&name),
                    hash(&format!("{name}_MASK")),
                    [r, g, b],
                )?
            } else {
                coat.clone()
            };
            (Some(paint), Some(coat))
        } else {
            (None, None)
        };
        let mut extras = Vec::new();
        let cars = directory.parent().ok_or("missing car directory")?;
        let spoiler = match spoiler_family(&preset.model) {
            "HATCH" => "SPOILER_HATCH",
            "CARRERA" => "SPOILER_CARRERA",
            "PORSCHES" => "SPOILER_PORSCHES",
            _ => "SPOILER",
        };
        for (key, slot, folder, mount) in [
            (preset.roof, 62, "ROOF", "ROOF_SCOOP"),
            (preset.spoiler, 44, spoiler, "SPOILER"),
            (preset.rims, 67, "WHEELS", "WHEEL"),
        ] {
            if part(key, slot).is_some_and(|row| row[5] >> 5 > 0) {
                extras.push(Accessory {
                    bytes: crate::vehicles::read(&cars.join(folder).join("GEOMETRY.BIN"))?,
                    mount,
                    key,
                });
            }
        }
        Ok(Self {
            body,
            hood_key: preset.hood,
            paint,
            coat,
            extras,
        })
    }

    /// The displayed part label can differ from the style number. Match the
    /// actual hashed geometry key, removing only the LOD suffix.
    pub fn matches_hood(&self, solid: &str) -> bool {
        matches_hood(self.hood_key, solid)
    }

    pub fn carbon_hood(&self, solid: &str) -> bool {
        solid
            .strip_suffix("_A")
            .is_some_and(|base| hash(&format!("{base}_CF")) == self.hood_key)
    }
}

fn matches_hood(key: u32, solid: &str) -> bool {
    solid.strip_suffix("_A").is_some_and(|base| {
        base.ends_with("_HOOD") && (hash(base) == key || hash(&format!("{base}_CF")) == key)
    })
}
