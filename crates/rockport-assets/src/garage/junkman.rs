//! The pvehicle reference points to an override-only collection. Its
//! seven arrays contain (class, attribute key, multiplier) records.
use super::*;
use crate::vehicles::JUNKMAN;
use std::collections::BTreeSet;

/// Apply the saved markers to a freshly built profile, after ordinary
/// packages and before deriving the drivetrain, axles and nitrous reservoir.
pub fn apply_junkman(
    index: &AttributeIndex<'_>,
    definition: Definition,
    profile: &mut VehicleProfile,
    parts: &BTreeSet<String>,
) -> Result<()> {
    if parts.is_empty() {
        return Ok(());
    }
    let reference = index
        .inherited_field(definition.collection, PVEHICLE, JUNKMAN, 12)?
        .filter(|b| word(b, 0) == JUNKMAN)
        .ok_or("missing Junkman collection")?;
    let node = word(reference, 4);
    for part in parts {
        // speed.exe 0x8f87a0, 28-byte rows. 0x677fe0 consults the field
        // at +0x14 and requires an installed system for induction and NOS.
        let (class, field) = match part.as_str() {
            "tires" => (TIRES, 0xc586_0f58),
            "brakes" => (BRAKES, 0x56c6_3b6f),
            "chassis" => (CHASSIS, 0xb649_5c9e),
            "transmission" => (TRANSMISSION, 0x25ae_629a),
            "engine" => (ENGINE, 0x9206_efd2),
            "induction" => (INDUCTION, 0x7546_359e),
            "nitrous" => (NOS, 0x452d_2634),
            _ => return Err(format!("invalid Junkman part {part}").into()),
        };
        if class == INDUCTION && !profile.collections.iter().any(|c| c.class == INDUCTION) {
            let factory = stock_induction(index, definition.collection)?
                .ok_or("Junkman induction requires a turbocharger or supercharger")?;
            profile.collections.push(factory);
        }
        let layout = &mut profile
            .collections
            .iter_mut()
            .find(|c| c.class == class)
            .ok_or_else(|| format!("cannot fit Junkman {part} without the base system"))?
            .layout;
        let rows = |size| {
            index
                .inherited_field(node, JUNKMAN, field, size)?
                .ok_or_else(|| Box::<dyn Error>::from("missing Junkman modifiers"))
        };
        let header = rows(8)?;
        let count = (word(header, 0) >> 16) as usize;
        if !(1..=20).contains(&count)
            || word(header, 0) & 0xffff < count as u32
            || word(header, 4) != 12
        {
            return Err("invalid Junkman modifier array".into());
        }
        let records = &rows(8 + count * 12)?[8..];
        for (i, record) in records.chunks_exact(12).enumerate() {
            let key = word(record, 4);
            let factor = scalar(record, 8);
            if word(record, 0) != class
                || !(0.01..=10.).contains(&factor)
                || records[..i * 12]
                    .chunks_exact(12)
                    .any(|r| word(r, 4) == key)
            {
                return Err("invalid Junkman modifier".into());
            }
            multiply(layout, class, key, factor)?;
        }
    }
    Ok(())
}

// 0x677b20 dispatches to 0x6761a0 (float) and 0x672ca0 (axle pair).
// Offsets and widths from the VLT class descriptors. Array descriptors
// reference the count/stride header. Only the live elements are scaled.
fn multiply(layout: &mut [u8], class: u32, key: u32, factor: f32) -> Result<()> {
    enum Field {
        Float(usize),
        Axles(usize),
        Array(usize, usize),
    }
    use Field::*;
    let field = match (class, key) {
        (ENGINE, 0xafcd_67bc) => Array(0, 9),
        (ENGINE, 0x82c5_5940) => Array(0x3c, 3),
        (TRANSMISSION, 0x5250_eb92) => Array(0x40, 9),
        (INDUCTION, 0x7168_ef58) => Float(0x18),
        (INDUCTION, 0x7a31_81c0) => Float(0),
        (NOS, 0xaa03_2196) => Float(0x10),
        (NOS, 0x8de2_7c3c) => Float(4),
        (BRAKES, 0x3a37_7301) => Axles(8),
        (BRAKES, 0xdc96_5a0c) => Float(0x10),
        (TIRES, 0xec09_6166) => Axles(0x38),
        (TIRES, 0xaafc_01b3) => Axles(0x20),
        (TIRES, 0xf177_be1b) => Axles(0x18),
        (TIRES, 0x64c4_3c4b) => Array(0, 4),
        (TIRES, 0xfef5_cc35) => Float(0x48),
        (CHASSIS, 0x3c86_0745) => Float(0x70),
        (CHASSIS, 0x6702_cff9) => Float(0x50),
        (CHASSIS, 0x802e_05df) => Axles(0x38),
        (CHASSIS, 0xe56d_ee24) => Float(0x6c),
        (CHASSIS, 0xc29b_0f17) => Float(0x68),
        (CHASSIS, 0xa0b4_9fc2) => Axles(8),
        _ => return Err(format!("unknown Junkman target {class:08x}/{key:08x}").into()),
    };
    let (offset, count) = match field {
        Float(at) => (at, 1),
        Axles(at) => (at, 2),
        Array(at, max) => {
            let count = array_count(layout, at, max)?;
            if count == 0 {
                return Err("invalid Junkman target array".into());
            }
            (at + 8, count)
        }
    };
    let values = layout
        .get_mut(offset..offset + count * 4)
        .ok_or("truncated Junkman target")?;
    for value in values.chunks_exact_mut(4) {
        let scaled = scalar(value, 0) * factor;
        if !scaled.is_finite() {
            return Err("nonfinite Junkman target".into());
        }
        value.copy_from_slice(&scaled.to_le_bytes());
    }
    Ok(())
}
