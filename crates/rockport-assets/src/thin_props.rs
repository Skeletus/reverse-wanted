//! Registered L2RA lights, signal heads, cables and vegetation with their native controllers.
pub const CABLE_SEQUENCE: u32 = 0x8dd4_259f;
pub const HEAD_SEQUENCE: u32 = 0x8baf_9651;
pub const LIGHT_SEQUENCE: u32 = 0x47ac_b450;
pub const SHRUB_SEQUENCE: u32 = 0xc817_fadc;
pub const TREE_SEQUENCE: u32 = 0x8151_0c36;

pub fn is_sequence(key: u32) -> bool {
    matches!(
        key,
        LIGHT_SEQUENCE | TREE_SEQUENCE | CABLE_SEQUENCE | SHRUB_SEQUENCE | HEAD_SEQUENCE
    )
}

pub(crate) fn source_sequence(attribute: u32) -> Option<u32> {
    match attribute {
        0x084d25c6 => Some(SHRUB_SEQUENCE),
        0x4c83e0a3 => Some(CABLE_SEQUENCE),
        0x66ab94c3 => Some(HEAD_SEQUENCE),
        0x2fa42b88 | 0x48527f4e => Some(LIGHT_SEQUENCE),
        0xd94f8a1d => Some(TREE_SEQUENCE),
        _ => None,
    }
}

// Attribute, solid and collision keys. Two similarly named Italian lamps have distinct resources.
pub(crate) const BINDINGS: &[(u32, u32, u32)] = &[
    (0x66ab94c3, 0xa1ce7590, 0xcce003f6), // XO_TrafficLightC_1b_00
    (0x66ab94c3, 0xeec8b251, 0x3c4d0c28), // XO_TrafficLightD_1b_00
    (0x084d25c6, 0x2be72c7d, 0xb6141773), // XT_Bush_Forest_Smack1a_
    (0x4c83e0a3, 0xede69ae5, 0x9c64013b), // XO_TrafficLightCableA_1
    (0x4c83e0a3, 0x3ae0d7a6, 0xdacd8a4e), // XO_TrafficLightCableB_1
    (0x2fa42b88, 0xf8249b1a, 0x18ab6297), // XO_FloodlightAS_1b_BC_0
    (0x2fa42b88, 0x13288c4a, 0x7efe134e), // XO_StreetLightCb_1b_00
    (0x2fa42b88, 0x048da638, 0xa5e6ccd5), // XO_StreetLight_ItalyJG_
    (0x2fa42b88, 0x07d9fc0e, 0xb1a4176b), // XO_TrafficLightA_1b_00
    (0x2fa42b88, 0x58496ba8, 0xb21a3f48), // XO_StreetLightC_1b_00
    (0x2fa42b88, 0x049fbeb9, 0xc4abb8ea), // XO_StreetLight_ItalyJG_
    (0x2fa42b88, 0x92d18c7f, 0xd11bf68f), // XO_LightPoleA_1b_00
    (0x2fa42b88, 0x54d438cf, 0xde0209bd), // XO_TrafficLightB_1b_00
    (0x48527f4e, 0xac9f8e94, 0x3783b778), // XO_IronLampHanging_1b_0
    (0x48527f4e, 0x8c325eac, 0x37d0c98f), // XO_StreetLightG_1b_00
    (0x48527f4e, 0x229d8580, 0x48c7f65b), // XO_IF_PowerLightA_1a_LL
    (0x48527f4e, 0x9de4525c, 0x61990580), // XO_CourtLightA_1b_00
    (0x48527f4e, 0x12554271, 0x66cb3a43), // XO_CP_StreetLight_1b_DW
    (0x48527f4e, 0xbe0aa00f, 0x745624d5), // XO_ParkLampA_1b_00
    (0x48527f4e, 0xe70dcd15, 0x83a9bad6), // XO_LightPostB_1a_00
    (0x48527f4e, 0xc49c3d4c, 0xa0d72f85), // XO_StreetLightM_1b_DW_0
    (0xd94f8a1d, 0x63f1cec4, 0x62520c2a), // XO_CT_CampusSmackTree_1
    (0xd94f8a1d, 0x23c3bda6, 0xf74a5592), // XO_CT_CampusSmackTreeB_
];
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires installed L2RA resources"]
    fn all_registered_thin_programs_bind_the_original_fragments() {
        let root = std::path::PathBuf::from(std::env::var_os("NFS_MW_ROOT").unwrap());
        let track = std::fs::read(root.join("TRACKS/L2RA.BUN")).unwrap();
        let attributes = std::fs::read(root.join("GLOBAL/attributes.bin")).unwrap();
        let catalog = crate::props::PropCatalog::from_sources(&track, &attributes).unwrap();
        let mut missing = Vec::new();
        for &(attr, solid, collider) in BINDINGS {
            let program = catalog.barrel_resources().find(|p| {
                p.solid_key == solid && p.collision_key == collider && p.source.key == attr
            });
            if let Some(program) = program {
                let expected = match collider {
                    0x48c7f65b | 0x83a9bad6 | 0xcce003f6 | 0x3c4d0c28 => 0,
                    0x18ab6297 | 0x61990580 => 2,
                    0xb6141773 | 0xd11bf68f | 0x9c64013b | 0xdacd8a4e => 3,
                    0x62520c2a => 4,
                    0xf74a5592 => 5,
                    _ => 1,
                };
                assert_eq!(program.fragments.len(), expected, "solid {solid:08x}");
                assert_eq!(program.source.sequence_key, source_sequence(attr).unwrap());
                assert_eq!(
                    program.source.mass,
                    if matches!(attr, 0x2fa42b88 | 0x48527f4e) {
                        200.
                    } else {
                        100.
                    }
                );
                assert_eq!(program.source.explosion_force_scale, 1.);
                assert!(!program.source.simple_body);
                for fragment in &program.fragments {
                    assert_eq!(
                        fragment.profile.simple_body,
                        fragment.profile.key == 0xaf4b9305
                    );
                }
                for i in 0..expected {
                    crate::impact_fragments::collision(program, i).unwrap();
                }
                assert_eq!(
                    program.source.contact_release,
                    match attr {
                        0xd94f8a1d => 10000.,
                        0x4c83e0a3 | 0x66ab94c3 => 0.,
                        0x084d25c6 => 1.,
                        _ => 7500.,
                    }
                );
            } else {
                missing.push(format!("{attr:08x}/{solid:08x}/{collider:08x}"));
            }
        }
        assert!(
            missing.is_empty(),
            "unresolved original resources: {missing:?}"
        );
    }
}
