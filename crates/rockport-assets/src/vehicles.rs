//! Local PC vehicle carriers and their VLT collection bindings.
use crate::attribute_layout::AttributeIndex;
use nfsmw_formats::{chunk, geometry, plain_tpk, texture, world_mesh};
use nfsmw_render::{Mesh, Scene, Texture, Vertex};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
    path::Path,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const ECAR: u32 = 0xa5b543b7;
const PVEHICLE: u32 = 0x4a97ec8f;
const FRONT_TIRE_OFFSET: u32 = 0x8d5beb72;
const TRAFFIC_TIRE: u32 = 0x896efc91;
const RIGID_BODY: u32 = 0x7c90bb38;
const ENGINE: u32 = 0xf1f5fbc7;
const TRANSMISSION: u32 = 0x07a7a3e5;
const CHASSIS: u32 = 0xafa210f0;
const TIRES: u32 = 0xbd38d1ca;
const BRAKES: u32 = 0x36350867;
const DAMAGE: u32 = 0xc1f0b434;
const CONTROLLER: u32 = 0x22515733;
const TOWED_VEHICLE: u32 = 0x9a5537fe;
const CLASSES: [u32; 10] = [
    ECAR,
    PVEHICLE,
    RIGID_BODY,
    ENGINE,
    TRANSMISSION,
    CHASSIS,
    TIRES,
    BRAKES,
    CONTROLLER,
    DAMAGE,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Powered,
    Towable,
}

#[derive(Clone, Copy, Debug)]
pub struct Definition {
    pub name: &'static str,
    pub collection: u32,
    pub role: Role,
    pub model_name: &'static str,
    pub model_collection: u32,
}

impl Definition {
    const fn powered(name: &'static str, collection: u32) -> Self {
        Self::variant(name, collection, name, collection)
    }

    const fn towable(name: &'static str, collection: u32) -> Self {
        Self {
            role: Role::Towable,
            ..Self::powered(name, collection)
        }
    }

    const fn variant(
        name: &'static str,
        collection: u32,
        model_name: &'static str,
        model_collection: u32,
    ) -> Self {
        Self {
            name,
            collection,
            role: Role::Powered,
            model_name,
            model_collection,
        }
    }
}

/// Concrete PC pvehicle collections under the street, van, truck, tractor,
/// trailer, and challenge-traffic families. Each model name is checked against
/// its original pvehicle string relocation when loaded.
pub const CIVILIAN: &[Definition] = &[
    Definition::powered("TRAF4DSEDA", 0xdf9b16d9),
    Definition::powered("TRAF4DSEDB", 0x662b2923),
    Definition::powered("TRAF4DSEDC", 0x5ec98756),
    Definition::powered("TRAFAMB", 0x6f67f7f5),
    Definition::towable("TRAFCAMPER", 0x68451621),
    Definition::powered("TRAFCEMTR", 0x46334d6a),
    Definition::powered("TRAFCOURT", 0xe67c8836),
    Definition::powered("TRAFDMPTR", 0xc56c1339),
    Definition::powered("TRAFFICCOUP", 0x531a3488),
    Definition::powered("TRAFFIRE", 0x08c7ece0),
    Definition::powered("TRAFGARB", 0xcc361a94),
    Definition::powered("TRAFHA", 0xa0c7bb59),
    Definition::powered("TRAFMINIVAN", 0xe6d4bee9),
    Definition::powered("TRAFNEWS", 0xdbb93c72),
    Definition::powered("TRAFPICKUPA", 0x7dbe89dd),
    Definition::powered("TRAFPIZZA", 0xebaf2926),
    Definition::powered("TRAFSTWAG", 0x43ce4bc3),
    Definition::powered("TRAFSUVA", 0x3e8ea090),
    Definition::powered("TRAFTAXI", 0xd601789e),
    Definition::powered("TRAFVANB", 0x53e7af7a),
    Definition::powered("SEMI", 0xd50b48ba),
    Definition::towable("TRAILERA", 0xd82f8a),
    Definition::towable("TRAILERB", 0x1caa5b90),
    Definition::towable("TRAILERCMT", 0x370dfa46),
    Definition::towable("TRAILERCON", 0x45c6aa31),
    Definition::towable("TRAILERCRATE", 0xa0ee61c6),
    Definition::towable("TRAILERLOG", 0xdcfbf79e),
    Definition::variant("SEMIA", 0xdd4d5c2c, "SEMI", 0xd50b48ba),
    Definition::variant("SEMIB", 0xa9b509c4, "SEMI", 0xd50b48ba),
    Definition::variant("SEMICMT", 0xc027e7c2, "SEMI", 0xd50b48ba),
    Definition::variant("SEMICON", 0x250dfafa, "SEMI", 0xd50b48ba),
    Definition::variant("SEMICRATE", 0xe8f93b21, "SEMI", 0xd50b48ba),
    Definition::variant("SEMILOG", 0x0a92cc67, "SEMI", 0xd50b48ba),
    Definition::variant("CS_SEMI", 0x347edf46, "SEMI", 0xd50b48ba),
    Definition::variant("CS_CTS_TRAFFICTRUCK", 0x743b3949, "PICKUPA", 0xd5964f79),
    Definition::variant("CS_CTS_TRAF_MINIVAN", 0x71ece0d8, "MINIVAN", 0xcbd51548),
    Definition::variant("CS_TRAFGARB", 0xa7471ac7, "GARB", 0x2366c35c),
    Definition::variant("CS_TRAFCEMENT", 0x51d9fffa, "CEMTR", 0xd8a58ec4),
    Definition::variant("CS_CLIO_TRAFTAXI", 0x7af01af1, "TAXI", 0x9b4199e9),
    Definition::variant("CS_CLIO_TRAFPIZZA", 0xc5f2c74b, "PIZZA", 0x888507b0),
];

#[derive(Debug)]
pub struct VehicleProfile {
    /// Original X-forward, Y-left, Z-up wheel pivots, with visual Z offset applied.
    pub wheels: [[f32; 4]; 4],
    pub mass: f32,
    pub inertia_scale: [f32; 3],
    pub collision_key: u32,
    pub ecar_offset: usize,
    pub pvehicle_offset: usize,
    pub collections: Vec<Collection>,
    pub towed_collection: Option<u32>,
}

#[derive(Debug)]
pub struct Drivetrain {
    pub torque_lb_ft: Vec<f32>,
    pub idle_rpm: f32,
    pub limiter_rpm: f32,
    pub torque_domain_max_rpm: f32,
    /// Original ordinal order: reverse, neutral, then each forward gear.
    pub ratios: Vec<f32>,
    pub efficiencies: Vec<f32>,
    pub final_drive: f32,
    pub front_drive_share: f32,
}

#[derive(Debug)]
pub struct AxleTuning {
    pub wheelbase_m: f32,
    pub track_m: [f32; 2],
    pub springs: [f32; 2],
    pub bump_damping: [f32; 2],
    pub rebound_damping: [f32; 2],
    pub tire_width_mm: [f32; 2],
    pub tire_aspect_percent: [f32; 2],
    pub rim_diameter_in: [f32; 2],
}

impl VehicleProfile {
    fn collection(&self, class: u32) -> Option<&[u8]> {
        self.collections
            .iter()
            .find(|row| row.class == class)
            .map(|row| row.layout.as_slice())
    }

    pub fn drivetrain(&self) -> Result<Option<Drivetrain>> {
        let (Some(engine), Some(transmission)) =
            (self.collection(ENGINE), self.collection(TRANSMISSION))
        else {
            return Ok(None);
        };
        let array = |layout: &[u8], offset: usize, limit: usize| -> Result<Vec<f32>> {
            let header = word(layout, offset);
            let count = (header >> 16) as usize;
            let capacity = (header & 0xffff) as usize;
            if count == 0 || count > capacity || capacity > limit || word(layout, offset + 4) != 4 {
                return Err("invalid original drivetrain array".into());
            }
            let values: Vec<_> = (0..count)
                .map(|i| scalar(layout, offset + 8 + i * 4))
                .collect();
            if values.iter().any(|value| !value.is_finite()) {
                return Err("nonfinite original drivetrain value".into());
            }
            Ok(values)
        };
        let result = Drivetrain {
            torque_lb_ft: array(engine, 0, 9)?,
            idle_rpm: scalar(engine, 0x5c),
            limiter_rpm: scalar(engine, 0x58),
            torque_domain_max_rpm: scalar(engine, 0x54),
            ratios: array(transmission, 0, 9)?,
            efficiencies: array(transmission, 0x40, 9)?,
            final_drive: scalar(transmission, 0x80),
            front_drive_share: scalar(transmission, 0x70),
        };
        if result.ratios.len() < 3
            || result.ratios[1] != 0.
            || result.efficiencies.len() < result.ratios.len()
            || ![
                result.idle_rpm,
                result.limiter_rpm,
                result.torque_domain_max_rpm,
                result.final_drive,
            ]
            .iter()
            .all(|value| value.is_finite() && *value > 0.)
            || !(0. ..=1.).contains(&result.front_drive_share)
        {
            return Err("invalid original drivetrain scalars".into());
        }
        Ok(Some(result))
    }

    pub fn axle_tuning(&self) -> Option<AxleTuning> {
        let chassis = self.collection(CHASSIS)?;
        let tires = self.collection(TIRES)?;
        let pair = |bytes: &[u8], offset| [scalar(bytes, offset), scalar(bytes, offset + 4)];
        Some(AxleTuning {
            wheelbase_m: scalar(chassis, 0x54),
            track_m: pair(chassis, 0x20),
            springs: pair(chassis, 0x38),
            bump_damping: pair(chassis, 0x30),
            rebound_damping: pair(chassis, 0x28),
            tire_width_mm: pair(tires, 0x40),
            tire_aspect_percent: pair(tires, 0x28),
            rim_diameter_in: pair(tires, 0x30),
        })
    }
}

#[derive(Debug)]
pub struct Collection {
    pub class: u32,
    pub node: u32,
    pub offset: usize,
    /// Original fixed-layout bytes excluding the sparse overrides.
    pub layout: Vec<u8>,
}

impl Collection {
    pub fn name(&self) -> &'static str {
        match self.class {
            ENGINE => "Engine",
            TRANSMISSION => "Transmission",
            CHASSIS => "Chassis",
            TIRES => "Tires",
            BRAKES => "Brakes",
            RIGID_BODY => "Rigid body",
            DAMAGE => "Damage",
            CONTROLLER => "Controller",
            _ => "Vehicle attribute",
        }
    }
}

fn word(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
}

fn scalar(bytes: &[u8], offset: usize) -> f32 {
    f32::from_bits(word(bytes, offset))
}

pub fn profile(index: &AttributeIndex<'_>, definition: Definition) -> Result<VehicleProfile> {
    let name = definition.collection;
    let (ecar, ecar_offset) = index.layout(definition.model_collection, ECAR, 80)?;
    let (body, pvehicle_offset) = index.layout(name, PVEHICLE, 60)?;
    if index.layout_string(pvehicle_offset, 0x1c)? != definition.model_name {
        return Err("pvehicle model string differs from the catalog carrier".into());
    }
    if word(ecar, 0) != 0x00040004 || word(ecar, 4) & 0xffff != 16 {
        return Err("unsupported civilian wheel position array".into());
    }
    let height = index.inherited_field(definition.model_collection, ECAR, FRONT_TIRE_OFFSET, 16)?;
    if height.is_some_and(|bytes| word(bytes, 0) != 0x00020002 || word(bytes, 4) != 4) {
        return Err("unsupported civilian tire offset array".into());
    }
    let wheels = std::array::from_fn(|i| {
        let mut wheel = std::array::from_fn(|j| scalar(ecar, 16 + i * 16 + j * 4));
        wheel[2] += height.map_or(0., |bytes| scalar(bytes, 8 + (i / 2) * 4));
        wheel
    });
    let mass = scalar(body, 56);
    let inertia_scale = std::array::from_fn(|i| scalar(body, i * 4));
    if !mass.is_finite()
        || mass <= 0.
        || inertia_scale.iter().any(|f| !f.is_finite() || *f <= 0.)
        || wheels.iter().flatten().any(|f| !f.is_finite())
        || wheels.iter().any(|wheel| wheel[3] <= 0.)
    {
        return Err("invalid original vehicle dimensions or mass".into());
    }
    let mut collections = Vec::new();
    for (class, size, array) in [
        (ENGINE, 96, true),
        (TRANSMISSION, 132, true),
        (CHASSIS, 116, true),
        (TIRES, 80, true),
        (BRAKES, 20, true),
        (RIGID_BODY, 260, false),
        (CONTROLLER, 0, false),
        (DAMAGE, 104, false),
    ] {
        let Some(reference) =
            index.inherited_field(name, PVEHICLE, class, if array { 20 } else { 12 })?
        else {
            continue;
        };
        let start = if array {
            // First element corresponds to the ordinary (no upgrades) loadout.
            if word(reference, 0) >> 16 == 0 || word(reference, 4) != 12 {
                return Err("unsupported vehicle collection array".into());
            }
            8
        } else {
            0
        };
        if word(reference, start) != class {
            return Err("vehicle collection reference class mismatch".into());
        }
        let node = word(reference, start + 4);
        let (layout, offset) = index.layout(node, class, size)?;
        collections.push(Collection {
            class,
            node,
            offset,
            layout: layout.to_vec(),
        });
    }
    Ok(VehicleProfile {
        wheels,
        mass,
        inertia_scale,
        collision_key: word(body, 24),
        ecar_offset,
        pvehicle_offset,
        collections,
        towed_collection: index
            .inherited_field(name, PVEHICLE, TOWED_VEHICLE, 12)?
            .map(|reference| {
                if word(reference, 0) != PVEHICLE {
                    return Err("towed vehicle reference class mismatch");
                }
                Ok(word(reference, 4))
            })
            .transpose()?,
    })
}

pub struct Source {
    root: std::path::PathBuf,
    attributes: Vec<u8>,
    globals: Vec<u8>,
    shared: BTreeMap<u32, Texture>,
    common: Vec<u8>,
    common_keys: BTreeSet<u32>,
}

fn read(path: &Path) -> Result<Vec<u8>> {
    if fs::metadata(path)?.len() > 64 * 1024 * 1024 {
        return Err(format!("vehicle carrier exceeds input limit: {}", path.display()).into());
    }
    Ok(fs::read(path)?)
}

fn compressed_keys(bytes: &[u8]) -> Result<BTreeSet<u32>> {
    let mut keys = BTreeSet::new();
    chunk::walk(bytes, 8, 100_000, |part, _| {
        if part.id == 0x33310002 {
            keys.extend(part.payload.chunks_exact(8).map(|row| word(row, 0)));
        }
        Ok(())
    })?;
    Ok(keys)
}

fn compressed(bytes: &[u8], keys: &[u32]) -> Result<BTreeMap<u32, Texture>> {
    Ok(
        plain_tpk::parse_compressed_selected(bytes, keys, texture::Limits::default())?
            .into_iter()
            .map(|t| {
                (
                    t.key,
                    Texture {
                        width: t.width.into(),
                        height: t.height.into(),
                        rgba: t.rgba.into(),
                    },
                )
            })
            .collect(),
    )
}

impl Source {
    pub fn open(root: &Path) -> Result<Self> {
        let globals = read(&root.join("GLOBAL/GLOBALB.BUN"))?;
        let shared = plain_tpk::parse(&globals, texture::Limits::default())?
            .into_iter()
            .map(|t| {
                (
                    t.key,
                    Texture {
                        width: t.width.into(),
                        height: t.height.into(),
                        rgba: t.rgba.into(),
                    },
                )
            })
            .collect();
        let common = read(&root.join("CARS/TEXTURES.BIN"))?;
        let common_keys = compressed_keys(&common)?;
        Ok(Self {
            root: root.to_owned(),
            attributes: read(&root.join("GLOBAL/ATTRIBUTES.BIN"))?,
            globals,
            shared,
            common,
            common_keys,
        })
    }

    pub fn attributes(&self) -> Result<AttributeIndex<'_>> {
        AttributeIndex::with_binary_relocations(&self.attributes, &CLASSES)
    }

    pub fn global_carrier(&self) -> &[u8] {
        &self.globals
    }

    pub fn model(&self, definition: Definition, profile: &VehicleProfile) -> Result<VehicleModel> {
        let directory = self.root.join("CARS").join(definition.model_name);
        let bytes = read(&directory.join("GEOMETRY.BIN"))?;
        let texture_bytes = read(&directory.join("TEXTURES.BIN"))?;
        let local_keys = compressed_keys(&texture_bytes)?;
        let solids = geometry::parse(&bytes)?;
        let mut model = VehicleModel {
            scene: Scene { meshes: Vec::new() },
            wheels: Vec::new(),
        };
        let mut textures = BTreeMap::new();
        let front = profile.wheels[0];
        let rear = profile.wheels[2];
        // The display pose settles the lowest of the original tire circles.
        let lift = (front[3] - front[2]).max(rear[3] - rear[2]);
        for solid in &solids {
            let Some(part) = solid
                .name
                .strip_prefix(definition.model_name)
                .and_then(|n| n.strip_prefix('_'))
            else {
                continue;
            };
            let attachment = part.starts_with("KIT00_ATTACHMENT") && part.ends_with("_A");
            if !attachment
                && !matches!(
                    part,
                    "KIT00_BODY_A"
                        | "KIT00_FRONT_TIRE_A"
                        | "KIT00_FRONT_WINDOW_A"
                        | "KIT00_DRIVER_A"
                )
            {
                continue;
            }
            let decoded = world_mesh::decode(solid)?;
            let is_tire = part == "KIT00_FRONT_TIRE_A";
            for draw in decoded.draws {
                let stored_key = solid.texture_keys[usize::from(draw.texture_slots[0])];
                // Draw initialization at 0x75f9eb installs TRAFFIC_TIRE for traffic.
                let key = if is_tire
                    && draw.name == "TIRE_KIT00_SIDEWALL"
                    && !local_keys.contains(&stored_key)
                    && !self.common_keys.contains(&stored_key)
                    && !self.shared.contains_key(&stored_key)
                {
                    TRAFFIC_TIRE
                } else {
                    stored_key
                };
                let generated_skin = draw.name == "BODY" && matches!(key, 0xe8ca9939 | 0xeb424977);
                if !textures.contains_key(&key) {
                    let texture = if local_keys.contains(&key) {
                        compressed(&texture_bytes, &[key])?.remove(&key)
                    } else if self.common_keys.contains(&key) {
                        compressed(&self.common, &[key])?.remove(&key)
                    } else if generated_skin {
                        // These generated SKIN1 surfaces retain their original vertex
                        // colors in the editor preview pending the native compositor.
                        Some(Texture {
                            width: 1,
                            height: 1,
                            rgba: vec![255; 4].into(),
                        })
                    } else {
                        self.shared.get(&key).cloned()
                    }
                    .ok_or_else(|| {
                        format!(
                            "{} {} unresolved texture {:08x}",
                            solid.name, draw.name, key
                        )
                    })?;
                    textures.insert(key, texture);
                }
                let placements: &[Option<usize>] = if is_tire {
                    &[Some(0), Some(1), Some(2), Some(3)]
                } else {
                    &[None]
                };
                for &wheel in placements {
                    // Camper uses a single axle duplicated in the four-slot ecar array.
                    if let Some(i) = wheel {
                        if profile.wheels[..i].contains(&profile.wheels[i]) {
                            continue;
                        }
                    }
                    let mut vertices = Vec::new();
                    let mut indices = Vec::new();
                    let mut remap = BTreeMap::new();
                    for i in &draw.indices {
                        let next = vertices.len() as u32;
                        indices.push(*remap.entry(*i).or_insert_with(|| {
                            let source = decoded.streams[draw.stream].vertices[*i as usize];
                            let [mut x, mut y, mut z] = source.position;
                            let [mut nx, mut ny, nz] = source.normal;
                            if let Some(index) = wheel {
                                let anchor = profile.wheels[index];
                                if anchor[1] > 0. {
                                    (x, y, nx, ny) = (-x, -y, -nx, -ny);
                                }
                                x += anchor[0];
                                y += anchor[1];
                                z += anchor[2];
                            }
                            vertices.push(Vertex {
                                position: [-y, z + lift, -x],
                                normal: [-ny, nz, -nx],
                                uv: source.uv,
                                color: if generated_skin {
                                    let [_, r, g, b] = source.color_argb.to_be_bytes();
                                    [r as f32 / 255., g as f32 / 255., b as f32 / 255., 1.]
                                } else {
                                    [1.; 4]
                                },
                            });
                            next
                        }));
                    }
                    if let Some(index) = wheel {
                        let [x, y, z, _] = profile.wheels[index];
                        model
                            .wheels
                            .push((model.scene.meshes.len(), index, [-y, z + lift, -x]));
                    }
                    model.scene.meshes.push(Mesh {
                        name: format!("{}::{}", solid.name, draw.name),
                        vertices,
                        indices,
                        texture: textures[&key].clone(),
                        tint: [1.; 4],
                        transparent: part == "KIT00_FRONT_WINDOW_A" || draw.name.contains("GLASS"),
                    });
                }
            }
        }
        if model.scene.meshes.is_empty() || model.wheels.is_empty() {
            return Err("vehicle carrier lacks a body or wheels".into());
        }
        Ok(model)
    }
}

pub struct VehicleModel {
    pub scene: Scene,
    /// Mesh index, native wheel slot, and display pivot for articulated rendering.
    pub wheels: Vec<(usize, usize, [f32; 3])>,
}
