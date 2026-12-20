//! Standard free-roam pursuit rows from GLOBAL/attributes.bin.
//! The fixed layout and inherited VLT fields belong to the same collection.
//! Field names describe the Rust interpretation of the original consumers.
use crate::attribute_layout::AttributeIndex;
use std::error::Error;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const CLASS: u32 = 0x551e22b3;
// VLT hashes of heat_01 through heat_05, in gameplay order.
const ROWS: [u32; 5] = [0xe1a5ce21, 0x6f9ce5c1, 0x5c9da40b, 0x7d4a777e, 0x59b2caef];
const SPECIAL: [u32; 2] = [0xb8f1f245, 0xf3e10b20];

#[derive(Clone, Copy, Debug, Default)]
pub struct Strategy {
    pub id: u32,
    pub delay: f32,
    pub weight: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Unit {
    pub keys: [u32; 3],
    pub limit: u32,
    pub weight: u32,
}

impl Unit {
    /// VLT vehicle key, including COPHELI for aerial slots.
    pub fn model(&self) -> u32 {
        self.keys[2]
    }
}

#[derive(Clone, Debug, Default)]
pub struct Profile {
    pub key: u32,
    pub heat_seconds: f32,
    pub factors: [f32; 15],
    pub speed_lag: f32,
    pub speed_gate_kmh: f32,
    pub bust_speed_kmh: f32,
    pub default_delay: f32,
    pub near_unit_range: f32,
    pub sight_range: f32,
    pub peripheral_range: f32,
    pub bounty: u32,
    pub strategies: Vec<Strategy>,
    pub formation_2: [f32; 2],
    pub formation_3: [f32; 2],
    pub ring: [f32; 2],
    pub ring_count: u32,
    pub fleet: Vec<Unit>,
    pub backup: u32,
    pub cooldown: f32,
    pub shelter_bonus: f32,
    pub backup_seconds: f32,
    pub backup_threshold: u32,
    pub roadblock_probability: f32,
    pub roadblock_spike_chance: f32,
}

/// Load once at session setup. Index zero corresponds to Heat 1.
pub fn profiles(attributes: &[u8]) -> Result<[Profile; 7]> {
    let index = AttributeIndex::new(attributes, &[CLASS])?;
    let mut result: [Profile; 7] = Default::default();
    for (slot, key) in result.iter_mut().zip(ROWS.into_iter().chain(SPECIAL)) {
        *slot = profile(&index, key)?;
    }
    Ok(result)
}

fn profile(index: &AttributeIndex<'_>, key: u32) -> Result<Profile> {
    let (layout, _) = index.layout(key, CLASS, 0xbc)?;
    let scalar = |field| -> Result<f32> {
        let value = index
            .inherited_scalar(key, CLASS, field)?
            .ok_or("missing pursuit scalar")?;
        nonnegative(value)
    };
    let integer = |field| -> Result<u32> {
        index
            .inherited_word(key, CLASS, field)?
            .ok_or_else(|| "missing pursuit integer".into())
    };
    // 0x443ba0 reads the divisor from +0x78 and the selected factor via
    // 0x403240. The caller supplies the mode and career index.
    let heat_seconds = float(layout, 0x78)?;
    let array = index
        .inherited_field(key, CLASS, 0x80deb840, 8 + 15 * 4)?
        .ok_or("missing Heat progression factors")?;
    let factors = progression(array, heat_seconds)?;
    let strategies = strategies(index, key)?;
    let fleet = fleet(layout)?;
    Ok(Profile {
        key,
        heat_seconds,
        factors,
        speed_lag: scalar(0x0f575b64)?,
        speed_gate_kmh: scalar(0xdb66950c)?,
        bust_speed_kmh: scalar(0x769e8d9e)?,
        default_delay: scalar(0x7648c884)?,
        near_unit_range: float(layout, 0x98)?,
        sight_range: float(layout, 0xb0)?,
        peripheral_range: float(layout, 0xb8)?,
        bounty: word(layout, 0x88),
        strategies,
        formation_2: [scalar(0x67a15750)?, scalar(0x858b1097)?],
        formation_3: [scalar(0xc146fc03)?, scalar(0x5c9f5f55)?],
        ring: [scalar(0x947542f2)?, integer(0x1e0af662)? as f32],
        ring_count: integer(0x0c77d463)?,
        fleet,
        backup: word(layout, 0x70),
        cooldown: float(layout, 0x90)?,
        shelter_bonus: scalar(0x7fcee250)?,
        backup_seconds: float(layout, 0xa0)?,
        backup_threshold: word(layout, 0x9c),
        roadblock_probability: float(layout, 0x5c)?,
        roadblock_spike_chance: scalar(0x5a318af6)?,
    })
}

fn progression(array: &[u8], base: f32) -> Result<[f32; 15]> {
    if array.len() != 68 || array[..8] != [15, 0, 15, 0, 4, 0, 0, 0] {
        return Err("unsupported Heat progression array".into());
    }
    let mut factors = [0.; 15];
    for (slot, row) in factors.iter_mut().zip(array[8..].chunks_exact(4)) {
        *slot = float(row, 0)?;
        let duration = base * *slot;
        if !duration.is_finite() || duration <= 0. {
            return Err("invalid Heat duration".into());
        }
    }
    Ok(factors)
}

fn strategies(index: &AttributeIndex<'_>, key: u32) -> Result<Vec<Strategy>> {
    // 0x402f90 / 0x402fb0 select the inherited array used by 0x443ba0.
    let array = |size| -> Result<&[u8]> {
        index
            .inherited_field(key, CLASS, 0x5c2a7972, size)?
            .ok_or_else(|| "missing pursuit strategy array".into())
    };
    let header = array(8)?;
    let count = count(header, 12, 64)?;
    let bytes = array(8 + count * 12)?;
    strategy_rows(&bytes[8..])
}

fn strategy_rows(rows: &[u8]) -> Result<Vec<Strategy>> {
    let mut strategies = Vec::with_capacity(rows.len() / 12);
    let mut total = 0.;
    for row in rows.chunks_exact(12) {
        let id = word(row, 0);
        if !(1..=7).contains(&id) {
            return Err("unknown pursuit strategy ID".into());
        }
        let weight = float(row, 8)?;
        total += weight;
        strategies.push(Strategy {
            id,
            delay: float(row, 4)?,
            weight,
        });
    }
    if total <= 0. || !total.is_finite() {
        return Err("invalid pursuit strategy weights".into());
    }
    Ok(strategies)
}

fn fleet(layout: &[u8]) -> Result<Vec<Unit>> {
    // Cops (key 0xa9811b93) occupies 0x50 bytes with three inline slots.
    let count = count(layout, 24, 3)?;
    let mut units = Vec::with_capacity(count);
    for row in layout[8..8 + count * 24].chunks_exact(24) {
        units.push(Unit {
            keys: [word(row, 0), word(row, 4), word(row, 8)],
            limit: word(row, 16),
            weight: word(row, 20),
        });
    }
    Ok(units)
}

fn count(header: &[u8], stride: u32, max: usize) -> Result<usize> {
    // The inline Cops array has fixed capacity even with one active slot.
    let capacity = u16::from_le_bytes(header[..2].try_into()?) as usize;
    let count = u16::from_le_bytes(header[2..4].try_into()?) as usize;
    if count == 0 || count > capacity || capacity > max || word(header, 4) != stride {
        return Err("unsupported pursuit array header".into());
    }
    Ok(count)
}

fn word(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
}

fn float(bytes: &[u8], offset: usize) -> Result<f32> {
    nonnegative(f32::from_bits(word(bytes, offset)))
}

fn nonnegative(value: f32) -> Result<f32> {
    if !value.is_finite() || value < 0. {
        return Err("invalid pursuit scalar".into());
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heat_factors_require_valid_divisors_and_exact_shape() {
        let mut bytes = [0; 68];
        bytes[..8].copy_from_slice(&[15, 0, 15, 0, 4, 0, 0, 0]);
        for (index, row) in bytes[8..].chunks_exact_mut(4).enumerate() {
            row.copy_from_slice(&(1.0 + index as f32).to_le_bytes());
        }
        assert_eq!(progression(&bytes, 2.).unwrap()[14], 15.);
        assert!(progression(&bytes, 0.).is_err());
        assert!(progression(&bytes, f32::MAX).is_err());
        assert!(progression(&bytes[..67], 2.).is_err());
        bytes[64..].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(progression(&bytes, 2.).is_err());
    }

    #[test]
    fn fleet_uses_active_slots_and_rejects_oversize_headers() {
        let mut layout = [0; 0x50];
        layout[..8].copy_from_slice(&[3, 0, 1, 0, 24, 0, 0, 0]);
        layout[16..20].copy_from_slice(&123u32.to_le_bytes());
        layout[24] = 4;
        let units = fleet(&layout).unwrap();
        assert_eq!(units.len(), 1);
        assert_eq!(units[0].model(), 123);
        assert_eq!(units[0].limit, 4);
        layout[2] = 4;
        assert!(fleet(&layout).is_err());
        layout[0] = 4;
        assert!(fleet(&layout).is_err());
        layout[..8].copy_from_slice(&[3, 0, 1, 0, 12, 0, 0, 0]);
        assert!(fleet(&layout).is_err());
    }

    #[test]
    fn strategy_rows_keep_order_and_reject_invalid_weights() {
        let mut rows = [0; 24];
        rows[0] = 6;
        rows[12] = 3;
        rows[16..20].copy_from_slice(&20f32.to_le_bytes());
        assert!(strategy_rows(&rows).is_err());
        rows[20..].copy_from_slice(&40f32.to_le_bytes());
        let entries = strategy_rows(&rows).unwrap();
        assert_eq!(entries[0].id, 6);
        assert_eq!(entries[1].delay, 20.);
        assert_eq!(entries[1].weight, 40.);
        rows[8..12].copy_from_slice(&(-1f32).to_le_bytes());
        assert!(strategy_rows(&rows).is_err());
    }

    #[test]
    #[ignore = "requires original installation via NFS_MW_ROOT"]
    fn installed_pursuit_profiles() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let attributes = std::fs::read(root.join("GLOBAL/attributes.bin")).unwrap();
        let rows = profiles(&attributes).unwrap();
        assert_eq!(rows.each_ref().map(|p| p.shelter_bonus), [4., 5., 6., 7., 8., 8., 8.]);
        assert_eq!(rows[5].fleet.iter().map(Unit::model).collect::<Vec<_>>(),
            [0xa4eb6688, 0x06465eb2, 0x2e149eac]);
        assert_eq!(rows[6].fleet.len(), 1);
        assert_eq!(rows[6].fleet[0].model(), 0x2e149eac);
        assert_eq!([rows[5].fleet[0].limit, rows[6].fleet[0].limit], [8, 6]);
        let rows: &[Profile; 5] = rows[..5].try_into().unwrap();
        assert_eq!(rows.each_ref().map(|p| p.sight_range), [151.; 5]);
        // The alternate 900-second rows have 51 here. The standard
        // heat_01..heat_05 rows allow all bearings to the outer limit.
        assert_eq!(rows.each_ref().map(|p| p.peripheral_range), [151.; 5]);
        assert_eq!(rows.each_ref().map(|p| p.heat_seconds), [1.; 5]);
        assert_eq!(
            rows.each_ref().map(|p| p.factors[0]),
            [120., 120., 120., 120., 600.]
        );
        assert_eq!(rows.each_ref().map(|p| p.factors[14]), [600.; 5]);
        assert_eq!(
            rows.each_ref().map(|p| p.speed_lag),
            [1.75, 1.5, 0.75, 0.5, 0.1]
        );
        assert_eq!(rows.each_ref().map(|p| p.fleet[0].limit), [4, 5, 7, 8, 10]);
        assert_eq!(
            rows.each_ref().map(|p| crate::vehicles::POLICE
                .iter()
                .find(|unit| unit.collection == p.fleet[0].model())
                .unwrap()
                .name),
            [
                "COPMIDSIZE",
                "COPGHOST",
                "COPGTO",
                "COPGTOGHOST",
                "COPSPORTHENCH"
            ]
        );
        assert_eq!(rows[4].fleet[1].model(), 0x06465eb2);
        assert_eq!(rows.each_ref().map(|p| p.backup), [5, 10, 15, 20, 25]);
        assert_eq!(
            rows.each_ref().map(|p| p.cooldown),
            [20., 45., 75., 90., 120.]
        );
        assert_eq!(
            rows.each_ref().map(|p| p.roadblock_spike_chance),
            [0., 0., 0., 70., 80.]
        );
        assert_eq!(rows.each_ref().map(|p| p.strategies.len()), [1, 1, 4, 4, 4]);
        assert_eq!(rows[2].strategies[1].id, 1);
        assert_eq!(rows[2].strategies[1].delay, 40.);
        assert_eq!(rows[2].strategies[1].weight, 60.);
        assert_eq!(rows[1].ring, [15., 5.]);
        assert_eq!(rows[2].ring_count, 6);
        assert_eq!(rows[4].formation_2, [1., 8.]);
        assert_eq!(rows[3].formation_3, [0.9, 7.]);
    }
}
