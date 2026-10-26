//! Race BMW base powertrain profile. Native consumers 0x672fe0, 0x691d40,
//! 0x691ac0 and 0x6af740; see analysis/m3/native-findings.md.
//! Container relocation rules reuse the M1 checked VPAK profile.
use std::error::Error;
type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn word(b: &[u8], p: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(
        b.get(p..p.checked_add(4).ok_or("attribute overflow")?)
            .ok_or("attribute bounds")?
            .try_into()?,
    ))
}
fn region(b: &[u8], p: usize, n: usize) -> Result<&[u8]> {
    b.get(p..p.checked_add(n).ok_or("attribute region overflow")?)
        .ok_or_else(|| "attribute region bounds".into())
}
pub(crate) fn layout(b: &[u8], class: u32, size: usize) -> Result<(&[u8], usize)> {
    record_layout(b, 0x4e085fb3, class, size)
}
pub(crate) fn record_layout(
    b: &[u8],
    name_hash: u32,
    class: u32,
    size: usize,
) -> Result<(&[u8], usize)> {
    if b.len() > 64 * 1024 * 1024 || b.get(..4) != Some(b"VPAK") || word(b, 4)? != 1 {
        return Err("unsupported attribute profile".into());
    }
    let a_start = word(b, 28)? as usize;
    let a = region(b, a_start, word(b, 20)? as usize)?;
    let v = region(b, word(b, 32)? as usize, word(b, 24)? as usize)?;
    let mut needle = name_hash.to_le_bytes().to_vec();
    needle.extend_from_slice(&class.to_le_bytes());
    let mut matches = v.windows(8).enumerate().filter(|(_, x)| *x == needle);
    let record = matches.next().ok_or("BMW class missing")?.0;
    if matches.next().is_some() {
        return Err("ambiguous BMW class".into());
    }
    let slot = record + 28;
    if word(v, slot)? != 0xeffecadd {
        return Err("unexpected class pointer placeholder".into());
    }
    let mut cursor = 0;
    let mut target = None;
    while cursor < v.len() {
        let total = word(v, cursor + 4)? as usize;
        if total < 8 {
            return Err("invalid attribute chunk".into());
        }
        let chunk = region(v, cursor, total)?;
        if &chunk[..4] == b"NrtP" {
            if !(total - 8).is_multiple_of(12) {
                return Err("invalid attribute relocation stride".into());
            }
            let mut source = None;
            for row in chunk[8..].chunks_exact(12) {
                let flags = word(row, 4)?;
                if flags & 0xffff == 2 {
                    source = Some(flags >> 16);
                }
                if source == Some(0)
                    && flags & 0xffff == 3
                    && word(row, 0)? as usize == slot
                    && (flags != 0x10003 || target.replace(word(row, 8)? as usize).is_some())
                {
                    return Err("unsupported or duplicate class relocation".into());
                }
            }
        }
        cursor += total;
    }
    let target = target.ok_or("BMW class relocation missing")?;
    Ok((region(a, target, size)?, a_start + target))
}
fn scalar(b: &[u8], p: usize) -> Result<f32> {
    let f = f32::from_bits(word(b, p)?);
    if !f.is_finite() {
        return Err("nonfinite powertrain value".into());
    }
    Ok(f)
}
pub fn read(bytes: &[u8]) -> Result<(nfsmw_vehicle::PowertrainConfig, String)> {
    let (engine, engine_offset) = layout(bytes, 0xf1f5fbc7, 0x60)?;
    let (transmission, transmission_offset) = layout(bytes, 0x07a7a3e5, 0x84)?;
    // Racer factory 0x689820 -> pvehicle wrapper 0x4e4ea0 -> owner
    // 0x689020 -> initializer 0x685240 -> rigid-body mass packet.
    let (pvehicle, pvehicle_offset) = layout(bytes, 0x4a97ec8f, 0x3c)?;
    // Exact observed array headers, without assuming generic capacity semantics.
    if word(engine, 0)? != 0x00090009
        || word(engine, 4)? != 4
        || word(transmission, 0)? != 0x00080009
        || word(transmission, 4)? != 4
    {
        return Err("unsupported BMW engine/transmission array profile".into());
    }
    let mut torque = [0.; 9];
    for (i, t) in torque.iter_mut().enumerate() {
        *t = scalar(engine, 8 + i * 4)?;
    }
    if scalar(transmission, 12)? != 0. {
        return Err("BMW neutral ratio is not zero".into());
    }
    let gears = (0..6)
        .map(|i| scalar(transmission, 16 + i * 4))
        .collect::<Result<Vec<_>>>()?;
    let config = nfsmw_vehicle::PowertrainConfig {
        torque_lb_ft: torque,
        rpm_min: scalar(engine, 0x5c)?,
        rpm_max: scalar(engine, 0x54)?,
        rpm_limit: scalar(engine, 0x58)?,
        forward_gears: gears,
        reverse_ratio: scalar(transmission, 8)?,
        final_drive: scalar(transmission, 0x80)?,
        mass_kg: scalar(pvehicle, 0x38)?,
        efficiency: 0.85,
    };
    let report=format!("Original engine layout {engine_offset:#x}, transmission layout {transmission_offset:#x}, pvehicle layout {pvehicle_offset:#x}.\nBase torque lb-ft {:?}; sample RPM range {}..{}, native input clamp {}.\nOriginal forward ratios {:?}, reverse {}, final drive {}.\nMass {}kg is verified through the racer rigid-body initializer; drivetrain efficiency {} remains provisional. Shifting, grip and response policies are not native-equivalent.\n",config.torque_lb_ft,config.rpm_min,config.rpm_max,config.rpm_limit,config.forward_gears,config.reverse_ratio,config.final_drive,config.mass_kg,config.efficiency);
    Ok((config, report))
}

/// Verified ordinary drag curve and crank divisor inputs, separate from the
/// still provisional road-force adapter. Native 0x6a0910 / 0x66bb00.
pub fn read_dynamics(
    bytes: &[u8],
) -> Result<nfsmw_vehicle::native_powertrain::PowertrainDynamicsConfig> {
    let (engine, _) = layout(bytes, 0xf1f5fbc7, 0x60)?;
    if word(engine, 0x3c)? != 0x00030003 || word(engine, 0x40)? != 4 {
        return Err("unsupported BMW engine drag array profile".into());
    }
    let config = nfsmw_vehicle::native_powertrain::PowertrainDynamicsConfig {
        drag_factors: (0..3)
            .map(|i| scalar(engine, 0x44 + 4 * i))
            .collect::<Result<Vec<_>>>()?,
        rotational_scale: scalar(engine, 0x50)?,
        idle_rpm: scalar(engine, 0x5c)?,
        domain_upper_rpm: scalar(engine, 0x54)?,
        limiter_rpm: scalar(engine, 0x58)?,
    };
    config.validate()?;
    Ok(config)
}

/// Chassis layout dimensions used by 0x68d6a0, without visual width calibration.
pub fn read_steering_dimensions(bytes: &[u8]) -> Result<(f32, f32)> {
    let (chassis, _) = layout(bytes, 0xafa210f0, 0x58)?;
    let result = (scalar(chassis, 0x54)?, scalar(chassis, 0x20)?);
    nfsmw_vehicle::native::steering_angles(0., result.0, result.1)?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed_container_is_rejected() {
        assert!(read(&[]).is_err());
        assert!(read(&[0; 128]).is_err());
    }
    #[test]
    #[ignore = "requires original NFS_MW_ROOT assets"]
    fn original_race_powertrain_and_nonfinite_mutation() {
        let root =
            std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").expect("set NFS_MW_ROOT"));
        let mut b = std::fs::read(root.join("GLOBAL/ATTRIBUTES.BIN")).unwrap();
        let (p, _) = read(&b).unwrap();
        let dynamics = read_dynamics(&b).unwrap();
        assert_eq!(dynamics.drag_factors, vec![0.7, 0.8, 0.9]);
        assert_eq!(dynamics.rotational_scale, 10.);
        assert_eq!(p.mass_kg, 1300.);
        assert_eq!(read_steering_dimensions(&b).unwrap(), (2.73, 1.608));
        assert_eq!(
            p.torque_lb_ft,
            [170., 251., 340., 428., 467., 452., 411., 375., 350.]
        );
        assert_eq!((p.rpm_min, p.rpm_max, p.rpm_limit), (800., 9500., 8500.));
        assert_eq!(p.forward_gears, vec![4.1, 2.53, 1.67, 1.23, 1., 0.83]);
        assert!((p.final_drive - 3.4).abs() < 1e-6);
        let (_, offset) = layout(&b, 0xf1f5fbc7, 0x60).unwrap();
        b[offset + 8..offset + 12].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(read(&b).is_err());
    }
}
