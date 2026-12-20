//! Dealer availability and compatible performance packages from the two local VPAKs.
pub(crate) mod appearance;
mod junkman;
use crate::{
    attribute_layout::AttributeIndex,
    vehicles::{
        read, scalar, word, Collection, Definition, VehicleProfile, BRAKES, CHASSIS, ENGINE,
        INDUCTION, NOS, PVEHICLE, RACERS, TIRES, TRANSMISSION,
    },
};
pub use junkman::apply_junkman;
pub use nfsmw_vehicle::performance::Nitrous;
use std::{collections::BTreeMap, error::Error, path::Path};

const FRONTEND: u32 = 0x8588_5722;
const PART_INFO: u32 = 0x1002_ea65;
const ENGINE_AUDIO: u32 = 0x50ea_b0e6;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Car {
    pub model: String,
    pub price: u32,
    /// First available after defeating this rank. 16 is the starting dealership.
    pub unlock: u8,
    /// A factory turbocharger or supercharger permits a Junkman marker
    /// before an aftermarket induction package has been purchased.
    pub stock_induction: bool,
    pub upgrades: Vec<Upgrade>,
    pub visuals: Vec<Visual>,
    pub store: Vec<Visual>,
}

/// Compatible part with its GLOBALB key. Labels are display-only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Visual {
    pub part: String,
    pub key: u32,
    pub name: String,
    pub level: u8,
    pub price: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Upgrade {
    pub part: String,
    pub level: u8,
    pub price: u32,
}

// Name, collection class, offset of <name>_upgrades in pvehicle, top FE level.
const PARTS: [(&str, u32, usize, u8); 7] = [
    ("engine", ENGINE, 0x28, 4),
    ("transmission", TRANSMISSION, 0x2c, 4),
    ("brakes", BRAKES, 0x34, 4),
    ("tires", TIRES, 0x3c, 3),
    ("induction", INDUCTION, 0x44, 3),
    ("chassis", CHASSIS, 0x48, 3),
    ("nitrous", NOS, 0x30, 3),
];

// FE names bodykits, spoilers, roofscoops, hoods, rims, paint, vinyls, huds.
const VISUALS: [(&str, u32, u8); 8] = [
    ("bodykit", 0x5b1e_953c, 4),
    ("spoiler", 0x1364_89b0, 5),
    ("roofscoop", 0x2797_bf7b, 6),
    ("hood", 0xe53f_ab52, 6),
    ("rims", 0xffcd_6677, 6),
    ("paint", 0x8c68_824d, 3),
    ("vinyls", 0xeed5_a92c, 6),
    ("hud", 0xebc5_26ee, 4),
];

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Validate saved slot assignments with the same choices used by the dealer.
/// The car directory is always derived from the installed racer roster.
pub fn validate_visuals(
    root: &Path,
    global: &[u8],
    model: &str,
    parts: &BTreeMap<String, u32>,
) -> Result<()> {
    if parts.is_empty() {
        return Ok(());
    }
    let car = RACERS
        .iter()
        .find(|car| car.name == model)
        .ok_or("fixed vehicle cannot equip visual parts")?;
    let available = appearance::options(root, global, car.name)?;
    for (part, &key) in parts {
        if !available.iter().any(|v| v.part == *part && v.key == key) {
            return Err(format!("{} cannot equip {part} {key:08x}", car.name).into());
        }
    }
    Ok(())
}

pub fn catalog(root: &Path) -> std::result::Result<Vec<Car>, String> {
    let load = || -> Result<_> {
        let attributes = read(&root.join("GLOBAL/attributes.bin"))?;
        let frontend = read(&root.join("GLOBAL/FE_ATTRIB.bin"))?;
        let global = read(&root.join("GLOBAL/GLOBALB.BUN"))?;
        let mut cars = dealer(&attributes, &frontend)?;
        let fe = AttributeIndex::new(&frontend, &[FRONTEND])?;
        let table = VISUALS
            .iter()
            .map(|&(part, class, top)| Ok((part, prices(&fe, class, top)?)))
            .collect::<Result<BTreeMap<_, _>>>()?;
        for car in &mut cars {
            let options = appearance::options(root, &global, &car.model)?;
            let kit = options
                .iter()
                .filter(|v| v.part == "bodykit")
                .max_by_key(|v| (v.level, &v.name))
                .map(|v| v.key);
            for mut option in options {
                if option.level == 7
                    || (option.part == "paint" && option.level == 3)
                    || (option.part == "bodykit" && Some(option.key) == kit)
                {
                    car.visuals.push(option.clone());
                }
                if option.level != 7 {
                    let cost = table
                        .get(option.part.as_str())
                        .and_then(|list| list.get(usize::from(option.level - 1)))
                        .ok_or("missing visual part price")?;
                    option.price = *cost;
                    car.store.push(option);
                }
            }
            car.store
                .sort_by(|a, b| (&a.part, a.level, &a.name).cmp(&(&b.part, b.level, &b.name)));
        }
        Ok(cars)
    };
    load().map_err(|error| format!("Dealer inventory: {error}"))
}

fn prices(fe: &AttributeIndex<'_>, class: u32, top: u8) -> Result<Vec<u32>> {
    let rows = |size| {
        fe.inherited_field(class, FRONTEND, PART_INFO, size)?
            .ok_or_else(|| Box::<dyn Error>::from("missing FECarPartInfo"))
    };
    let header = rows(8)?;
    let count = usize::from(top) + 2; // stock, purchasable tiers, then the special slot
    if word(header, 0) != 0x10001 * count as u32 || word(header, 4) != 12 {
        return Err("invalid FECarPartInfo array".into());
    }
    let bytes = rows(8 + count * 12)?;
    // The performance marker at level 7 is a reward, never a cash purchase.
    if PARTS.iter().any(|p| p.1 == class) {
        let at = 8 + (count - 1) * 12;
        if word(bytes, at) != 7 || scalar(bytes, at + 8) != 0. {
            return Err("invalid FE performance reward slot".into());
        }
    }
    let mut values = Vec::new();
    for level in 1..=top {
        let offset = 8 + usize::from(level) * 12;
        let price = scalar(bytes, offset + 8);
        if word(bytes, offset) != u32::from(level)
            || !(1.0..=1_000_000.0).contains(&price)
            || price.fract() != 0.
        {
            return Err("invalid vehicle part price".into());
        }
        values.push(price as u32);
    }
    Ok(values)
}

// 0x672f50 tests both ends of the boost curve. A naturally aspirated
// vehicle still has a reference to the zero-boost default collection.
fn stock_induction(index: &AttributeIndex<'_>, id: u32) -> Result<Option<Collection>> {
    let rows = index
        .inherited_field(id, PVEHICLE, INDUCTION, 20)?
        .filter(|row| word(row, 0) >> 16 > 0 && word(row, 4) == 12 && word(row, 8) == INDUCTION)
        .ok_or("invalid factory induction reference")?;
    let node = word(rows, 12);
    let (layout, offset) = index.layout(node, INDUCTION, 28)?;
    Ok(
        (scalar(layout, 0) > 0. || scalar(layout, 24) > 0.).then(|| Collection {
            class: INDUCTION,
            node,
            offset,
            layout: layout.to_vec(),
        }),
    )
}

fn dealer(attributes: &[u8], frontend: &[u8]) -> Result<Vec<Car>> {
    let index = AttributeIndex::new(attributes, &[PVEHICLE, INDUCTION])?;
    let fe = AttributeIndex::new(frontend, &[FRONTEND])?;
    let table = PARTS
        .iter()
        .map(|&(_, class, _, top)| prices(&fe, class, top))
        .collect::<Result<Vec<_>>>()?;
    let mut cars = Vec::new();
    for definition in RACERS {
        let id = definition.collection;
        let reference = index
            .inherited_field(id, PVEHICLE, FRONTEND, 12)?
            .ok_or("missing racer frontend reference")?;
        if word(reference, 0) != FRONTEND {
            return Err("invalid racer frontend reference".into());
        }
        let (info, _) = fe.layout(word(reference, 4), FRONTEND, 0x5a)?;
        let price = word(info, 0x4c);
        if info[0x58] == 0 || price == 0 {
            continue;
        }
        let unlock = info[0x59];
        if info[0x58] != 1 || !(1..=16).contains(&unlock) || price > 1_000_000 {
            return Err("invalid dealership row".into());
        }
        let (profile, _) = index.layout(id, PVEHICLE, 0x4c)?;
        let mut upgrades = Vec::new();
        for (&(part, _, at, top), prices) in PARTS.iter().zip(&table) {
            let count = u8::try_from(word(profile, at))?;
            let stock = top
                .checked_sub(count)
                .ok_or("invalid pvehicle upgrade count")?;
            upgrades.extend((stock + 1..=top).map(|level| Upgrade {
                part: part.into(),
                level,
                price: prices[usize::from(level - 1)],
            }));
        }
        cars.push(Car {
            model: definition.name.into(),
            price,
            unlock,
            stock_induction: stock_induction(&index, id)?.is_some(),
            upgrades,
            visuals: Vec::new(),
            store: Vec::new(),
        });
    }
    cars.sort_by_key(|car| (std::cmp::Reverse(car.unlock), car.price));
    Ok(cars)
}

/// 0x678ad0 divides the vehicle's relative stage by its upgrade count.
/// 0x678730 uses references 0 and 1 for two endpoints, or 1 and 2 when
/// the factory loadout has a separate entry (e.g. an empty NOS bottle).
pub fn tune(
    index: &AttributeIndex<'_>,
    definition: Definition,
    profile: &mut VehicleProfile,
    stages: &BTreeMap<String, u8>,
) -> Result<()> {
    let (body, _) = index.layout(definition.collection, PVEHICLE, 0x4c)?;
    for (name, &level) in stages {
        let &(_, class, at, top) = PARTS
            .iter()
            .find(|part| part.0 == name)
            .ok_or_else(|| format!("unsupported performance part {name}"))?;
        let count = u8::try_from(word(body, at))?;
        let stock = top.checked_sub(count).ok_or("invalid performance levels")?;
        if !(stock + 1..=top).contains(&level) {
            return Err(format!("{} cannot equip {name} {level}", definition.name).into());
        }
        let references = |size| {
            index
                .inherited_field(definition.collection, PVEHICLE, class, size)?
                .ok_or_else(|| Box::<dyn Error>::from("missing performance part array"))
        };
        let header = references(8)?;
        let n = (word(header, 0) >> 16) as usize;
        if !(2..=3).contains(&n) || word(header, 0) & 0xffff < n as u32 || word(header, 4) != 12 {
            return Err("invalid performance part array".into());
        }
        let rows = references(8 + 12 * n)?;
        let fraction = f32::from(level - stock) / f32::from(count);
        let size = match class {
            ENGINE => 96,
            TRANSMISSION => 132,
            CHASSIS => 116,
            TIRES => 80,
            BRAKES => 20,
            INDUCTION => 28,
            NOS => 32,
            _ => unreachable!(),
        };
        let read_row = |i: usize| -> Result<_> {
            let offset = 8 + i * 12;
            if word(rows, offset) != class {
                return Err("incorrect performance part reference class".into());
            }
            let node = word(rows, offset + 4);
            let (layout, offset) = index.layout(node, class, size)?;
            Ok(Collection {
                class,
                node,
                offset,
                layout: layout.to_vec(),
            })
        };
        let mut row = read_row(n - 1)?;
        if fraction < 1. {
            let lower = read_row(n - 2)?;
            blend(class, &lower.layout, &mut row.layout, fraction)?;
        }
        if class == NOS && decode_nitrous(&row.layout).is_none() {
            return Err("invalid installed nitrous package".into());
        }
        profile.collections.retain(|old| old.class != class);
        profile.collections.push(row);
    }
    Ok(())
}

fn array_count(layout: &[u8], offset: usize, capacity: usize) -> Result<usize> {
    let header = layout
        .get(offset..offset + 8)
        .ok_or("truncated performance array")?;
    let count = (word(header, 0) >> 16) as usize;
    if count > capacity || word(header, 0) & 0xffff != capacity as u32 || word(header, 4) != 4 {
        return Err("invalid performance array".into());
    }
    Ok(count)
}

// 0x677ce0 takes the larger live array length. 0x676280 and 0x672bc0
// blend scalar and axle values with absent elements read as zero. This
// includes the extra forward gear on five-to-six-speed conversions.
fn blend(class: u32, low: &[u8], high: &mut [u8], fraction: f32) -> Result<()> {
    let t = f64::from(fraction);
    let mix = |high: &mut [u8], a: f32, b: f32| -> Result<()> {
        let value = ((1. - t) * f64::from(a) + t * f64::from(b)) as f32;
        if !value.is_finite() {
            return Err("nonfinite performance tuning value".into());
        }
        high.copy_from_slice(&value.to_le_bytes());
        Ok(())
    };
    // The fixed-size arrays precede the ordinary float fields.
    let capacities: &[usize] = match class {
        ENGINE => &[9, 2, 3],
        TRANSMISSION => &[9, 3, 9],
        TIRES => &[4],
        _ => &[],
    };
    let mut offset = 0;
    for &capacity in capacities {
        let n = array_count(low, offset, capacity)?;
        let m = array_count(high, offset, capacity)?;
        high[offset + 2..offset + 4].copy_from_slice(&(n.max(m) as u16).to_le_bytes());
        offset += 8;
        for i in 0..n.max(m) {
            let at = offset + i * 4;
            let a = if i < n { scalar(low, at) } else { 0. };
            let b = if i < m { scalar(high, at) } else { 0. };
            mix(&mut high[at..at + 4], a, b)?;
        }
        offset += capacity * 4;
    }
    for at in (offset..high.len()).step_by(4) {
        let value = scalar(high, at);
        mix(&mut high[at..at + 4], scalar(low, at), value)?;
    }
    Ok(())
}

/// 0x692930 selects refill time by road speed, with a separate cooldown.
/// 0x66bc10 and 0x66bc40 consume boost and duration respectively.
pub fn nitrous(profile: &VehicleProfile) -> Option<Nitrous> {
    let row = profile.collections.iter().find(|row| row.class == NOS)?;
    decode_nitrous(&row.layout)
}

fn decode_nitrous(layout: &[u8]) -> Option<Nitrous> {
    let b = layout.get(..32)?;
    let nos = Nitrous {
        cooldown_s: scalar(b, 0),
        boost: scalar(b, 4),
        refill_min_s: scalar(b, 12),
        duration_s: scalar(b, 16),
        refill_max_s: scalar(b, 20),
        max_mph: scalar(b, 24),
        min_mph: scalar(b, 28),
    };
    nos.valid().then_some(nos)
}

/// Select the car's installed recording array. As an independent policy, map
/// the available engine stages uniformly onto its ordered sound sets.
pub fn sound_node(
    index: &AttributeIndex<'_>,
    definition: Definition,
    engine_level: Option<u8>,
) -> Result<u32> {
    let id = definition.collection;
    let array = |size| {
        index
            .inherited_field(id, PVEHICLE, ENGINE_AUDIO, size)?
            .ok_or_else(|| Box::<dyn Error>::from("missing engine audio array"))
    };
    let header = array(8)?;
    let count = word(header, 0) >> 16;
    if !(1..=4).contains(&count) || (word(header, 0) & 0xffff) < count || word(header, 4) != 12 {
        return Err("invalid engine audio array".into());
    }
    let selected = match engine_level {
        Some(level) => {
            let (body, _) = index.layout(id, PVEHICLE, 0x2c)?;
            let steps = word(body, 0x28);
            let level = u32::from(level);
            if !(1..=4).contains(&steps) || level > 4 || level <= 4 - steps {
                return Err("invalid engine stage for sound".into());
            }
            (count - 1) * (level + steps - 4) / steps
        }
        None => 0,
    };
    let at = 8 + selected as usize * 12;
    let reference = array(at + 12)?;
    if word(reference, at) != ENGINE_AUDIO {
        return Err("wrong engine audio reference type".into());
    }
    Ok(word(reference, at + 4))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_truncated_carriers() {
        assert!(dealer(b"VPAK", b"VPAK").is_err());
        assert!(decode_nitrous(&[0; 31]).is_none());
        assert!(decode_nitrous(&[0; 32]).is_none());
    }

    #[test]
    fn installed_dealership_and_stages() -> Result<()> {
        let Some(root) = std::env::var_os("NFS_MW_ROOT") else {
            return Ok(());
        };
        let cars = catalog(Path::new(&root))?;
        assert_eq!(cars.len(), 32);
        assert_eq!(cars.iter().map(|c| c.upgrades.len()).sum::<usize>(), 598);
        for car in &cars {
            for (slot, _, _) in VISUALS {
                assert!(
                    car.visuals.iter().any(|v| v.part == slot),
                    "{} {slot}",
                    car.model
                );
                assert!(car.store.iter().any(|v| v.part == slot));
            }
            assert!(car.visuals.iter().all(|v| v.price == 0));
            assert!(car.store.iter().all(|v| v.price > 0 && v.level < 7));
        }
        let gti = cars.iter().find(|c| c.model == "GTI").unwrap();
        assert!(gti.stock_induction);
        assert!(
            !cars
                .iter()
                .find(|c| c.model == "PUNTO")
                .unwrap()
                .stock_induction
        );
        for car in &cars {
            let nitrous: Vec<_> = car
                .upgrades
                .iter()
                .filter(|u| u.part == "nitrous")
                .map(|u| (u.level, u.price))
                .collect();
            assert_eq!(nitrous, [(1, 4900), (2, 12500), (3, 18000)]);
        }
        assert!(gti
            .store
            .iter()
            .any(|v| v.name == "BODY_04" && v.price == 10000));
        assert!(!gti.store.iter().any(|v| v.name == "BODY_05"));
        let colors: std::collections::BTreeSet<_> = gti
            .store
            .iter()
            .filter(|v| v.part == "paint")
            .map(|v| (v.level, v.price))
            .collect();
        assert_eq!(colors, [(1, 500), (2, 1000), (3, 1500)].into());
        let unavailable = BTreeMap::from([("hood".to_owned(), 0)]);
        let global = read(&Path::new(&root).join("GLOBAL/GLOBALB.BUN"))?;
        let color = appearance::factory_color(&global, "GTI")?;
        assert!(gti
            .store
            .iter()
            .any(|v| v.name == "GLOSS_L1_COLOR40" && v.key == color));
        assert!(validate_visuals(Path::new(&root), &global, "GTI", &unavailable).is_err());
        let starters: Vec<_> = cars
            .iter()
            .filter(|car| car.unlock == 16)
            .map(|car| (car.model.as_str(), car.price))
            .collect();
        assert_eq!(
            starters,
            [
                ("COBALTSS", 26000),
                ("IS300", 27000),
                ("PUNTO", 27000),
                ("GTI", 35000)
            ]
        );
        let engine = |model| {
            cars.iter()
                .find(|car| car.model == model)
                .unwrap()
                .upgrades
                .iter()
                .filter(|u| u.part == "engine")
                .map(|u| (u.level, u.price))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            engine("PUNTO"),
            [(1, 5500), (2, 14200), (3, 29800), (4, 98000)]
        );
        assert_eq!(engine("CARRERAGT"), [(4, 98000)]);
        Ok(())
    }

    #[test]
    fn installed_tuning_uses_valid_powertrain_and_running_gear() -> Result<()> {
        use crate::vehicles::{profile, Source};
        let Some(root) = std::env::var_os("NFS_MW_ROOT") else {
            return Ok(());
        };
        let source = Source::open(Path::new(&root))?;
        let index = source.attributes()?;
        for car in catalog(Path::new(&root))? {
            let def = *RACERS.iter().find(|d| d.name == car.model).unwrap();
            let mut stages = BTreeMap::new();
            let mut previous = profile(&index, def)?;
            let initial = previous.drivetrain()?.unwrap();
            for upgrade in car.upgrades {
                let class = PARTS.iter().find(|p| p.0 == upgrade.part).unwrap().1;
                stages.insert(upgrade.part, upgrade.level);
                let mut body = profile(&index, def)?;
                tune(&index, def, &mut body, &stages)?;
                let drive = body.drivetrain()?.unwrap();
                let motor = body.stock_engine(&index, def, &drive)?;
                body.pursuit_acceleration(&index, def, &drive)?;
                assert!(body.axle_tire_forces().is_some() && body.suspension_rates().is_some());
                let row = body
                    .collections
                    .iter()
                    .find(|row| row.class == class)
                    .unwrap();
                if let Some(last) = previous.collections.iter().find(|row| row.class == class) {
                    assert_ne!(row.layout, last.layout, "{} {}", car.model, row.name());
                }
                if class == NOS {
                    let bottle = nitrous(&body).unwrap();
                    let t = f32::from(upgrade.level) / 3.;
                    assert!((bottle.duration_s - (2.5 + 2.5 * t)).abs() < 1e-6);
                    assert!((bottle.boost - (0.75 + 0.25 * t)).abs() < 1e-6);
                    assert_eq!(bottle.min_mph, 50.);
                }
                if class == INDUCTION {
                    assert!(motor.induction.high_boost > 0. || motor.induction.low_boost > 0.);
                }
                if car.model == "COBALTSS" && class == TRANSMISSION && upgrade.level == 1 {
                    assert_eq!(initial.ratios.len(), 7);
                    assert_eq!(drive.ratios.len(), 8);
                    assert_eq!(drive.ratios[7], 0.59 * 0.25);
                }
                if car.model == "PUNTO" {
                    assert!(drive.torque_lb_ft[3] > initial.torque_lb_ft[3]);
                }
                previous = body;
            }
        }
        Ok(())
    }

    #[test]
    fn installed_junkman_updates_live_fields_and_preserves_array_headers() -> Result<()> {
        use crate::vehicles::{profile, Source};
        let Some(root) = std::env::var_os("NFS_MW_ROOT") else {
            return Ok(());
        };
        let root = Path::new(&root);
        let source = Source::open(root)?;
        let index = source.attributes()?;
        for car in catalog(root)? {
            let def = *RACERS.iter().find(|d| d.name == car.model).unwrap();
            let mut body = profile(&index, def)?;
            assert!(nitrous(&body).is_none());
            assert!(apply_junkman(&index, def, &mut body, &["nitrous".into()].into()).is_err());
            assert_eq!(
                apply_junkman(&index, def, &mut body, &["induction".into()].into()).is_ok(),
                car.stock_induction
            );
            let mut body = profile(&index, def)?;
            let mut parts = BTreeMap::new();
            for item in &car.upgrades {
                parts.insert(item.part.clone(), item.level);
            }
            tune(&index, def, &mut body, &parts)?;
            let original = body.drivetrain()?.unwrap();
            let stock = body.stock_engine(&index, def, &original)?;
            let suspension = body.axle_tuning().unwrap();
            let bottle = nitrous(&body).unwrap();
            assert_eq!(
                (bottle.cooldown_s, bottle.boost, bottle.duration_s),
                (2., 1., 5.)
            );
            assert_eq!((bottle.min_mph, bottle.max_mph), (50., 100.));
            assert_eq!((bottle.refill_min_s, bottle.refill_max_s), (50., 30.));
            let brakes = |profile: &VehicleProfile| {
                let row = profile
                    .collections
                    .iter()
                    .find(|c| c.class == BRAKES)
                    .unwrap();
                [scalar(&row.layout, 8), scalar(&row.layout, 12)]
            };
            let initial_brakes = brakes(&body);
            let markers = parts.into_keys().collect();
            apply_junkman(&index, def, &mut body, &markers)?;
            let drive = body.drivetrain()?.unwrap();
            let motor = body.stock_engine(&index, def, &drive)?;
            assert_eq!(original.ratios, drive.ratios);
            assert_eq!(drive.efficiencies[2], original.efficiencies[2] * 1.1);
            assert_eq!(drive.torque_lb_ft[3], original.torque_lb_ft[3] * 1.1);
            assert_eq!(
                motor.induction.high_boost,
                stock.induction.high_boost * 1.15
            );
            let axle = body.axle_tuning().unwrap();
            assert_eq!(axle.springs, suspension.springs.map(|x| x * 1.05));
            assert_eq!(axle.drag, suspension.drag * 0.9);
            assert_eq!(
                axle.lateral_coefficient,
                suspension.lateral_coefficient.map(|x| x * 1.02)
            );
            assert_eq!(brakes(&body), initial_brakes.map(|x| x * 1.2));
            assert!(body.axle_tire_forces().is_some());
            let bottle = nitrous(&body).unwrap();
            assert_eq!((bottle.boost, bottle.duration_s), (1.02, 5.5));
        }
        Ok(())
    }
}
