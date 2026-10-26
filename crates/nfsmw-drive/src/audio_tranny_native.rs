//! Original DualGinsu CAR_TRANNY activation and nine-word control packet.
//!
//! speed.exe SHA256 80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c.
//! 4ee1c0 creates this separate bank at component+30; 4ee3e0 updates it.
//! See analysis/m5/vehicle-audio-whine-native.md for source and adapter limits.
//! This module does not alter engine audio, the physical drivetrain or gains
//! belonging to CAR, CAR_SWTN or the reverse-only CAR_WHINE component.

/// 4ee1c0@4ee2ef..4ee30d: only cache role0 and engineaudio byte+a3 enable
/// this bank. Role0 is the same explicit original local-player route used by
/// the player RPM curve; it must not be inferred from the selected bank name.
pub(crate) fn enabled(cache_role: i32, profile_a3: u8) -> bool {
    cache_role == 0 && profile_a3 != 0
}

/// 4ee1c0 initializes packet+4..+24 before registering descriptor914814,
/// whose name descriptor8f0260 identifies CAR_TRANNY. This is not the main
/// engine packet or a hypothetical new engine sample layer.
pub(crate) fn initial_packet(bank_index: i32) -> [i32; 9] {
    [bank_index.clamp(0, 60), 0, 0, 0, 0, 25000, 0, 32767, 0]
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct SpatialContext {
    /// Source spatial packet+4 high15 bits. Independent of Hybrid/Engine gains.
    pub transmission_gain_q15: i32,
    /// Source spatial packet+0 low16 bits, or0 when native panning is disabled.
    pub pan: i32,
    /// Result of4ea620(source+8 low16 signed cents), already converted to Q12
    /// frequency ratio. Centered listener cents0 maps to4096, not0.
    pub doppler_ratio_q12: i32,
    /// Source spatial packet+8 high15 bits, before the native25000 cap.
    pub filter: i32,
    /// Original SFXCTL_Tunnel+cc and+d0, respectively.
    pub tunnel_cc: i32,
    pub tunnel_d0: i32,
}

/// Complete 4ee3e0@4ee681..4ee80e CAR_TRANNY update.
///
/// cache+a4 is402240's length of the linear-velocity vector read by4b15e0;
/// 897dec is exactly15.0. It is neither engine RPM nor RPM divided by a gear
/// ratio. State input is original SFXCTL_Shifting+38, not physical clutch state.
/// The packet is consumed by the original compiled CAR_TRANNY bank controller;
/// its words are not direct device pitch or gain commands.
pub(crate) fn packet(
    velocity: [f32; 3],
    bank_index: i32,
    audio_shift_state: u32,
    spatial: SpatialContext,
) -> [i32; 9] {
    let speed =
        (velocity[0] * velocity[0] + velocity[1] * velocity[1] + velocity[2] * velocity[2]).sqrt();
    [
        bank_index.clamp(0, 60),
        ((speed * f32::from_bits(0x4170_0000)) as i32).clamp(0, 10000),
        spatial.transmission_gain_q15.clamp(0, 32787),
        spatial.pan.clamp(0, 65536),
        spatial.doppler_ratio_q12.clamp(-16383, 16383),
        spatial.filter.clamp(0, 25000),
        spatial.tunnel_cc.clamp(0, 32767),
        spatial.tunnel_d0.clamp(0, 32767),
        i32::from(audio_shift_state != 0),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_creation_gate_and_initial_words() {
        assert!(enabled(0, 1));
        assert!(enabled(0, 255));
        assert!(!enabled(0, 0));
        for role in [-1, 1, 2, 3, 4] {
            assert!(!enabled(role, 1));
        }
        // Installed BMW profile94=66 and+a3=1. Native bank clamp is60,
        // although the main CAR engine bank preserves66.
        assert_eq!(initial_packet(66), [60, 0, 0, 0, 0, 25000, 0, 32767, 0]);
    }

    #[test]
    fn original_packet_uses_velocity_length_and_separate_spatial_gain() {
        let context = SpatialContext {
            transmission_gain_q15: 20000,
            pan: 1234,
            doppler_ratio_q12: 4096,
            filter: 24000,
            tunnel_cc: 0,
            tunnel_d0: 0,
        };
        // Length(3,4,12)=13; source multiplication15 produces195. These
        // original words do not depend on throttle, crank RPM or engine gain.
        assert_eq!(
            packet([3., 4., 12.], 66, 0, context),
            [60, 195, 20000, 1234, 4096, 24000, 0, 0, 0]
        );
        assert_eq!(packet([-3., -4., -12.], 66, 7, context)[1], 195);
        assert_eq!(packet([-3., -4., -12.], 66, 7, context)[8], 1);
        assert_eq!(packet([0.; 3], 66, 0, context)[1], 0);
    }

    #[test]
    fn original_packet_preserves_asymmetric_integer_caps() {
        assert_eq!(
            packet(
                [1000., 0., 0.],
                -1,
                2,
                SpatialContext {
                    transmission_gain_q15: 40000,
                    pan: 70000,
                    doppler_ratio_q12: -20000,
                    filter: 30000,
                    tunnel_cc: -1,
                    tunnel_d0: 40000,
                }
            ),
            [0, 10000, 32787, 65536, -16383, 25000, 0, 32767, 1]
        );
    }
}
