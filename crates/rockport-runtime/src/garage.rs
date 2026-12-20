//! Resolve a saved ride during project preparation. Only the existing on-disk
//! roster supplies carrier paths, even when the document came from the editor.
use crate::{
    career::{FinalDrive, Profile, Ride, Tuning},
    pursuit_grounds::Unit,
};
use nfsmw_formats::event_barriers::races;
use rockport_assets::vehicles::{
    Definition, Source, VehicleModel, CIVILIAN, POLICE, RACERS, RACE_BMW,
};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    path::{Path, PathBuf},
};

pub const FIELD: &str = "career_vehicle";

#[derive(Clone, Copy, Debug)]
pub(crate) struct EngineSound {
    pub node: u32,
    pub idle: f32,
    pub limiter: f32,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields)]
pub(crate) struct Selection {
    pub model: String,
    pub preset: Option<String>,
    #[serde(default)]
    pub upgrades: BTreeMap<String, u8>,
    #[serde(default)]
    pub visuals: BTreeMap<String, u32>,
    #[serde(default)]
    pub automatic: bool,
    #[serde(default)]
    pub final_drive: FinalDrive,
    #[serde(default)]
    pub junkman: BTreeSet<String>,
    #[serde(default)]
    pub tuning: Tuning,
}

fn instrument_number(key: u32) -> Result<u8, Box<dyn Error>> {
    match key {
        0x6122_37c0 => Ok(10),
        0x6122_37a0..=0x6122_37a8 => Ok((key - 0x6122_379f) as u8),
        _ => Err("Invalid gauge face".into()),
    }
}

/// Match the installed engine's dial range without launching a full session.
pub struct Instruments(f32);

impl Instruments {
    pub fn new(root: &Path, ride: &Ride) -> Result<Self, Box<dyn Error>> {
        let def = definition(&ride.model).ok_or("Unsupported car")?;
        let source = Source::open(root)?;
        let index = source.attributes()?;
        let mut profile = rockport_assets::vehicles::profile(&index, def)?;
        rockport_assets::garage::tune(&index, def, &mut profile, &ride.upgrades)?;
        rockport_assets::garage::apply_junkman(&index, def, &mut profile, &ride.junkman)?;
        let drivetrain = profile.drivetrain()?.ok_or("Missing drivetrain")?;
        Ok(Self(drivetrain.limiter_rpm))
    }
    pub fn layers(
        &self,
        root: &Path,
        key: u32,
    ) -> Result<[nfsmw_render::Texture; 3], Box<dyn Error>> {
        crate::hud_assets::instruments(root, self.0, instrument_number(key)?)
    }
}

impl Selection {
    pub fn load(
        &self,
        root: &Path,
    ) -> Result<(Option<Unit>, Option<VehicleModel>), Box<dyn Error>> {
        let source = Source::open(root)?;
        self.assemble(root, &source)
    }

    fn assemble(
        &self,
        root: &Path,
        source: &Source,
    ) -> Result<(Option<Unit>, Option<VehicleModel>), Box<dyn Error>> {
        let presets = races::presets(source.global_carrier())?;
        let preset = self
            .preset
            .as_ref()
            .map(|name| {
                presets
                    .get(name)
                    .filter(|p| p.model == self.model)
                    .cloned()
                    .ok_or_else(|| format!("Vehicle preset {name} does not match {}", self.model))
            })
            .transpose()?;
        let mut def = definition(&self.model)
            .ok_or_else(|| format!("Unsupported player car {}", self.model))?;
        if (!self.junkman.is_empty() || self.tuning != Tuning::default())
            && (def.name == RACE_BMW.name || !RACERS.iter().any(|d| d.name == def.name))
        {
            return Err("This vehicle has a fixed loadout".into());
        }
        if def.name == RACE_BMW.name {
            if !self.upgrades.is_empty() || !self.visuals.is_empty() || !self.final_drive.factory()
            {
                return Err("Race BMW has a fixed loadout".into());
            }
            if self.preset.as_deref() != Some("M3GTRCAREERSTART") {
                // Keep the established high-detail race BMW scene and dynamics.
                return Ok((None, None));
            }
            def.collection = 0x39da_e0f8; // m3gtre46careerstart
        }
        let index = source.attributes()?;
        rockport_assets::garage::validate_visuals(
            root,
            source.global_carrier(),
            &self.model,
            &self.visuals,
        )?;
        let mut row = preset.unwrap_or_else(|| races::Preset {
            model: def.model_name.into(),
            ..Default::default()
        });
        let mut custom_hud = 0;
        for (part, &key) in &self.visuals {
            match part.as_str() {
                "hood" => row.hood = key,
                "bodykit" => row.body = key,
                "rims" => row.rims = key,
                "spoiler" => row.spoiler = key,
                "roofscoop" => row.roof = key,
                "paint" => row.paint = key,
                "vinyls" => row.vinyl = key,
                "hud" => custom_hud = instrument_number(key)?,
                _ => return Err(format!("invalid vehicle part {part}").into()),
            }
        }
        let (mut unit, model) = Unit::equipped(source, &index, def, Some(self), Some(&row))?;
        if !self.final_drive.factory() {
            if !RACERS.iter().any(|d| d.name == def.name) {
                return Err("This vehicle has a fixed transmission".into());
            }
            unit.adjust_final_drive(self.final_drive);
        }
        unit.custom_hud = custom_hud;
        unit.sound_node = Some(rockport_assets::garage::sound_node(
            &index,
            def,
            self.upgrades.get("engine").copied(),
        )?);
        Ok((Some(unit), Some(model)))
    }
}

/// Only inputs that affect the displayed vehicle. Changing the active slot,
/// Heat, gearbox, or speedometer must not evict the player's showroom scene.
/// The second field is the ride-height slider. It moves the body alone.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Preview(Selection, i8);

impl Default for Preview {
    fn default() -> Self {
        Self::stock(RACE_BMW.name)
    }
}

impl Preview {
    pub fn player(profile: Option<&Profile>) -> Self {
        profile
            .and_then(Profile::current)
            .map(Self::ride)
            .unwrap_or_default()
    }
    pub fn stock(model: &str) -> Self {
        Self(
            Selection {
                model: model.to_owned(),
                ..Default::default()
            },
            0,
        )
    }
    pub fn preset(model: &str, preset: &str) -> Self {
        let mut key = Self::stock(model);
        // Both story BMW drivetrains use the same detailed player meshes.
        if model != RACE_BMW.name {
            key.0.preset = Some(preset.to_owned());
        }
        key
    }
    pub fn ride(ride: &Ride) -> Self {
        let mut key = match &ride.preset {
            Some(preset) => Self::preset(&ride.model, preset),
            None => Self::stock(&ride.model),
        };
        key.0.visuals.clone_from(&ride.visuals);
        key.0.visuals.remove("hud");
        key.1 = ride.tuning.ride_height;
        key
    }
    pub fn with_visual(mut self, part: &str, key: u32) -> Self {
        if part != "hud" {
            self.0.visuals.insert(part.to_owned(), key);
        }
        self
    }
    pub fn model(&self) -> &str {
        &self.0.model
    }
    pub fn load(&self, root: &Path) -> Result<nfsmw_render::Scene, String> {
        Showroom::new(root.to_owned()).load(self)
    }
}

/// Keep immutable GLOBAL and shared vehicle carriers for the life of one
/// preview worker. A normal preview uses the same assembly as a live launch.
pub struct Showroom {
    root: PathBuf,
    source: Option<Source>,
}

impl Showroom {
    pub fn new(root: PathBuf) -> Self {
        Self { root, source: None }
    }
    pub fn load(&mut self, key: &Preview) -> Result<nfsmw_render::Scene, String> {
        if key.model() == RACE_BMW.name && key.0.visuals.is_empty() && key.0.upgrades.is_empty() {
            return crate::drive::load_studio_car(&self.root).map_err(|e| e.to_string());
        }
        let source = match &self.source {
            Some(source) => source,
            None => self
                .source
                .insert(Source::open(&self.root).map_err(|e| e.to_string())?),
        };
        let (_, model) = key
            .0
            .assemble(&self.root, source)
            .map_err(|e| e.to_string())?;
        let mut model = model.ok_or("Missing showroom vehicle")?;
        if key.1 != 0 {
            let delta = f32::from(key.1) / 5. * 0.0254;
            for (i, part) in model.scene.meshes.iter_mut().enumerate() {
                if !model.wheels.iter().any(|w| w.0 == i) {
                    for vertex in &mut part.vertices {
                        vertex.position[1] += delta;
                    }
                }
            }
        }
        Ok(model.scene)
    }
}

fn definition(model: &str) -> Option<Definition> {
    RACERS
        .iter()
        .chain(POLICE.iter())
        .chain(CIVILIAN.iter().filter(|def| def.name.starts_with("CS_")))
        .find(|def| def.name == model || def.model_name == model)
        .copied()
}

#[cfg(test)]
mod performance_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    use nfsmw_vehicle::{CollisionWorld, Input, Triangle, FIXED_DT};

    #[test]
    fn unknown_car_cannot_supply_a_carrier_path() {
        assert!(definition("../GTI").is_none());
        assert!(definition("TRAILERLOG").is_none());
    }

    #[test]
    fn original_ride_encoding_and_preview_identity_survive_tuning() {
        let text = r#"{"model":"GTI","preset":null,"upgrades":{},"visuals":{},"strikes":0,"limit":3,"heat":1.0}"#;
        let mut ride: Ride = serde_json::from_str(text).unwrap();
        assert_eq!(ride.final_drive, FinalDrive::Factory);
        assert_eq!(serde_json::to_string(&ride).unwrap(), text);
        let key = Preview::ride(&ride);
        ride.final_drive = FinalDrive::Short;
        ride.strikes = 2;
        ride.heat = 3.;
        ride.visuals.insert("hud".into(), 0x6122_37a0);
        ride.tuning.steering = 2;
        ride.upgrades.insert("chassis".into(), 1);
        assert_eq!(Preview::ride(&ride), key);
        ride.tuning.ride_height = 2;
        assert_ne!(Preview::ride(&ride), key);
        ride.tuning.ride_height = 0;
        ride.visuals.insert("paint".into(), 1);
        assert_ne!(Preview::ride(&ride), key);
        assert_eq!(Preview::ride(&ride), key.with_visual("paint", 1));
        assert_eq!(Preview::player(None), Preview::default());
    }

    #[test]
    #[ignore = "requires local game data"]
    fn installed_tuning_adjusts_launch_without_mutating_other_rides() -> Result<(), Box<dyn Error>>
    {
        use crate::career::{Action, Activity, Book, Stage};
        let root = PathBuf::from(std::env::var_os("NFS_MW_ROOT").ok_or("set NFS_MW_ROOT")?);
        let book = Book::load(&root)?;
        let p = Profile::fixture(&book, Stage::Open, 15)?;
        let source = Source::open(&root)?;
        let test = |setting: FinalDrive| -> Result<f32, Box<dyn Error>> {
            let next = p.act(&book, Action::Tune(setting))?;
            let t = next.launch(&book, Activity::Roam(None))?;
            let doc = t.document(&book, true)?;
            let selection: Selection = serde_json::from_value(doc.project.extra[FIELD].clone())?;
            assert_eq!(selection.final_drive, setting);
            let (unit, _) = selection.assemble(&root, &source)?;
            let launch = unit.unwrap().launch_acceleration(1);
            assert_eq!(next.cash, p.cash);
            assert_eq!(Preview::player(Some(&next)), Preview::player(Some(&p)));
            Ok(launch)
        };
        let base = test(FinalDrive::Factory)?;
        assert!((test(FinalDrive::Short)? / base - 1.05).abs() < 1e-5);
        assert!((test(FinalDrive::Tall)? / base - 0.95).abs() < 1e-5);
        assert_eq!(p.current().unwrap().final_drive, FinalDrive::Factory);
        Ok(())
    }

    #[test]
    #[ignore = "reads each installed car and runs a 120 Hz acceleration test"]
    fn installed_player_fleet() -> Result<(), Box<dyn Error>> {
        let root = std::env::var_os("NFS_MW_ROOT").ok_or("missing NFS_MW_ROOT")?;
        let root = Path::new(&root);
        let data = std::fs::read(root.join("GLOBAL/gameplay.bin"))?;
        let carrier = std::fs::read(root.join("GLOBAL/GLOBALB.BUN"))?;
        let catalog = nfsmw_formats::event_barriers::career::catalog(&data, &carrier)?;
        for hud in 1..=10 {
            crate::hud_assets::load_variant(root, 6500. + 1000. * f32::from(hud % 4), hud)?;
        }
        let attributes = std::fs::read(root.join("GLOBAL/attributes.bin"))?;
        let handling = crate::native_handling::read(root, &attributes, 0)?
            .0
            .into_config();
        let road = |x: f32, z: f32| Vec3::new(x, 0., z);
        let world = CollisionWorld::new(vec![
            Triangle::new(road(-100., -100.), road(-100., 100.), road(100., -100.)),
            Triangle::new(road(100., -100.), road(-100., 100.), road(100., 100.)),
        ])?;
        let mut errors = Vec::new();
        let check = |ride: &Selection| -> Result<(), Box<dyn Error>> {
            let (unit, model) = ride.load(root)?;
            if let Some(unit) = unit {
                let sound = unit.player_sound().ok_or("missing sound selection")?;
                let profile = crate::audio_assets::load_engine_profile(root, sound.node)?;
                assert_eq!(profile.node, sound.node);
                let model = model.unwrap();
                assert!(!model.wheels.is_empty());
                if ride.visuals.contains_key("rims") {
                    assert!(model.wheels.iter().all(|(i, _, _)| !model.scene.meshes[*i]
                        .name
                        .contains("KIT00_FRONT_TIRE_A")));
                    assert!(model
                        .scene
                        .meshes
                        .iter()
                        .any(|m| m.name.starts_with("SPOILER_STYLE")));
                    assert!(model
                        .scene
                        .meshes
                        .iter()
                        .any(|m| m.name.starts_with("ROOF_STYLE")));
                }
                let mut vehicle =
                    unit.build_vehicle(&world, (Vec3::ZERO, 0.), handling.clone(), true)?;
                for _ in 0..360 {
                    vehicle.step(
                        Input {
                            throttle: 1.,
                            ..Default::default()
                        },
                        FIXED_DT,
                        &world,
                    );
                }
                if !vehicle.state.position.is_finite() || vehicle.state.speed < 1. {
                    return Err(
                        format!("did not accelerate at 3s: {:?}", vehicle.state.position).into(),
                    );
                }
            }
            Ok(())
        };
        let mut cases = Vec::new();
        for car in rockport_assets::garage::catalog(root)? {
            cases.push(Selection {
                model: car.model.clone(),
                preset: None,
                upgrades: Default::default(),
                visuals: Default::default(),
                automatic: true,
                final_drive: FinalDrive::Factory,
                ..Default::default()
            });
            let mut upgrades = BTreeMap::new();
            for part in car.upgrades {
                upgrades.insert(part.part, part.level);
            }
            let mut visuals = BTreeMap::new();
            for part in car.store {
                visuals.entry(part.part).or_insert(part.key);
            }
            cases.push(Selection {
                model: car.model.clone(),
                preset: None,
                upgrades: Default::default(),
                visuals,
                automatic: true,
                final_drive: FinalDrive::Factory,
                ..Default::default()
            });
            let mut visuals = BTreeMap::new();
            for part in car.visuals {
                visuals.entry(part.part).or_insert(part.key);
            }
            cases.push(Selection {
                model: car.model,
                preset: None,
                upgrades,
                visuals,
                automatic: true,
                final_drive: FinalDrive::Factory,
                ..Default::default()
            });
        }
        let preset = |model: &str, id: &str| Selection {
            model: model.into(),
            preset: Some(id.into()),
            upgrades: Default::default(),
            automatic: true,
            final_drive: FinalDrive::Factory,
            visuals: Default::default(),
            ..Default::default()
        };
        cases.push(preset(RACE_BMW.name, &catalog.intro_preset));
        cases.push(preset(RACE_BMW.name, &catalog.finale.preset));
        for c in &catalog.challenges {
            cases.push(preset(&c.model, &c.preset));
        }
        for r in &catalog.ranks {
            cases.push(preset(&r.model, &r.preset));
        }
        for ride in &cases {
            if let Err(error) = check(ride) {
                errors.push(format!("{} {:?}: {error}", ride.model, ride.preset));
            }
        }
        eprintln!("Checked {} vehicle configurations", cases.len());
        assert!(errors.is_empty(), "{}", errors.join("\n"));
        Ok(())
    }
}
