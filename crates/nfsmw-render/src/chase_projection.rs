//! Primary-player projection recovered from speed.exe 0x6cf400, View ID 1.
//!
//! The original computes its X and Y angle scales separately. The Y half-angle
//! uses target height/width * 1.15 before integer angle conversion; using a usual
//! perspective-FOV aspect conversion would change the recovered algorithm.
//! Evidence: analysis/m5/chase-camera-cadence-projection/ and cadence report.

use glam::{Mat4, Vec4};

/// Recovered primary View 1 projection, adapted to RH/Y-up, wgpu Z in [0, 1].
///
/// `aspect` is the host render target width / height. View IDs 1, 2, 4 and 5
/// share this original aspect branch; other original view modes are not exposed.
/// The original Y-down and positive-Z camera conventions are converted here;
/// X/Y angle scale magnitudes retain the native independent-axis calculation.
pub fn matrix(fov_turns: u16, aspect: f32, near: f32, far: f32) -> Mat4 {
    let (half_x, half_y) = half_angles(fov_turns, aspect);
    let x_scale = cotangent(half_x);
    let y_scale = cotangent(half_y);
    let z_scale = far / (near - far);
    Mat4::from_cols(
        Vec4::new(x_scale, 0.0, 0.0, 0.0),
        Vec4::new(0.0, y_scale, 0.0, 0.0),
        Vec4::new(0.0, 0.0, z_scale, -1.0),
        Vec4::new(0.0, 0.0, z_scale * near, 0.0),
    )
}

/// Full vertical angle after the original half-angle integer quantization.
/// This is diagnostic state, not a substitute for the two-axis projection.
pub fn vertical_fov_degrees(fov_turns: u16, aspect: f32) -> f32 {
    let (_, half_y) = half_angles(fov_turns, aspect);
    f32::from(half_y) * (720.0 / 65536.0)
}

/// Optional projection from the user's recorded WidescreenFix configuration:
/// installed ASI SHA 7d0c4df27985f958..., FixFOV=1, Scaling=1, primary View 1.
///
/// This modifies projection only. It does not alter original camera attributes,
/// camera transforms, physics, or the unmodified `matrix` implementation.
/// Evidence: analysis/m5/chase-camera-widescreen-evidence.{md,json}, ASI hook
/// 10015fc0, installation1001075d..10010956, original6cf4ea..6cf5e2.
pub fn recording_matrix(fov_turns: u16, aspect: f32, near: f32, far: f32) -> Mat4 {
    let (half_x, half_y, x_numerator) = recording_angles(fov_turns, aspect);
    // Sine storage and cotangent semantics match the unmodified projection.
    // f64 approximates the original x87 intermediate precision.
    let x_scale = recording_cotangent(half_x, x_numerator);
    let y_scale = recording_cotangent(half_y, f32::from_bits(0x3fa0_0000));
    let z_scale = far / (near - far);
    Mat4::from_cols(
        Vec4::new(x_scale, 0.0, 0.0, 0.0),
        Vec4::new(0.0, y_scale, 0.0, 0.0),
        Vec4::new(0.0, 0.0, z_scale, -1.0),
        Vec4::new(0.0, 0.0, z_scale * near, 0.0),
    )
}

/// Effective diagnostic angle inferred from the recorded projection's Y scale.
/// The extra native numerator means this is not simply twice its Y half-angle.
pub fn recording_vertical_fov_degrees(fov_turns: u16, aspect: f32) -> f32 {
    let (_, half_y, _) = recording_angles(fov_turns, aspect);
    let y_scale = recording_cotangent(half_y, f32::from_bits(0x3fa0_0000));
    (2.0 * (1.0 / y_scale).atan()).to_degrees()
}

fn recording_angles(fov_turns: u16, aspect: f32) -> (u16, u16, f32) {
    // Initialization10012336..10012357 uses SSE scalar f32 divisions, followed
    // by Scaling1 division10010797. These executable constants are not fitted.
    let relative_aspect = aspect / f32::from_bits(0x3faa_aaab);
    let reciprocal_aspect = 1.0 / relative_aspect;
    let x_numerator = reciprocal_aspect / f32::from_bits(0x3f86_8c4a);
    // Hook10015fc0 returns0.75. Retained JE6cf4fa still takes the native1.15
    // multiplication6cf50b, whose product is stored f32 at6cf515.
    let ratio =
        (f64::from(f32::from_bits(0x3f40_0000)) * f64::from(f32::from_bits(0x3f93_3333))) as f32;
    let half_x = (f64::from(fov_turns) * 0.5) as u16;
    let half_y =
        (f64::from(fov_turns) * f64::from(ratio) * f64::from(f32::from_bits(0x3f19_999a))) as u16;
    (half_x, half_y, x_numerator)
}

fn recording_cotangent(angle: u16, numerator: f32) -> f32 {
    let sine = native_sine(angle) as f32;
    let cosine = native_sine(angle.wrapping_add(0x4000));
    (f64::from(numerator) / (f64::from(sine) / cosine)) as f32
}

fn half_angles(fov_turns: u16, aspect: f32) -> (u16, u16) {
    // 6cf4f0..6cf515 first stores H/W as f32, then the 1.15 product as f32.
    // The aspect argument is the renderer adapter for the original integer
    // target dimensions. No native screen-size globals are imported.
    let height_over_width = (1.0_f64 / f64::from(aspect)) as f32;
    let ratio = (f64::from(height_over_width) * f64::from(f32::from_bits(0x3f93_3333))) as f32;
    // 7c4b80 converts x87 values to integer with truncation toward zero.
    // Both products are nonnegative in the primary player's valid FOV domain.
    let half_x = (f64::from(fov_turns) * 0.5) as u16;
    let half_y = (f64::from(fov_turns) * f64::from(ratio) * 0.5) as u16;
    (half_x, half_y)
}

fn cotangent(angle: u16) -> f32 {
    // 6cf548/58b stores the sine return to f32 before division by cosine;
    // the cosine remains extended precision. f64 approximates x87 extended
    // intermediates; this translation does not claim bit-exact x87 results.
    let sine = native_sine(angle) as f32;
    let cosine = native_sine(angle.wrapping_add(0x4000));
    (cosine / f64::from(sine)) as f32
}

fn native_sine(angle: u16) -> f64 {
    // 45db30 polynomial and source f32 constants; 45dbf0 adds a quarter turn.
    let scalar = |bits| f64::from(f32::from_bits(bits));
    let mut x = f64::from(angle) * scalar(0x38c9_0fdb);
    let mut sign = 1.0;
    if x >= scalar(0x4096_cbe4) {
        x -= scalar(0x40c9_0fdb);
    } else if x >= scalar(0x3fc9_0fdb) {
        x -= scalar(0x4049_0fdb);
        sign = -1.0;
    }
    let x2 = x * x;
    let x3 = x2 * x;
    let x5 = x3 * x2;
    let x7 = x5 * x2;
    let x9 = x7 * x2;
    (x9 * scalar(0x3638_ef1d)
        + ((x5 * scalar(0x3c08_8889) + (x - x3 * scalar(0x3e2a_aaab))) - x7 * scalar(0x3950_0d01)))
        * sign
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primary_projection_uses_native_two_axis_angles() {
        let fov_90 = 0x4000;
        assert_eq!(half_angles(fov_90, 16.0 / 9.0), (8192, 5299));
        assert_eq!(half_angles(fov_90, 4.0 / 3.0), (8192, 7065));
        assert!((vertical_fov_degrees(fov_90, 16.0 / 9.0) - 58.216553).abs() < 0.00001);
        let projection = matrix(fov_90, 16.0 / 9.0, 0.1, 1000.0);
        assert!((projection.x_axis.x - 1.0).abs() < 0.00001);
        // The recovered linear angle/aspect branch differs from cot(FOV/2)*W/H.
        assert!((projection.y_axis.y - projection.x_axis.x * (16.0 / 9.0)).abs() > 0.01);
    }

    #[test]
    fn projection_adapter_preserves_up_and_depth_boundaries() {
        let projection = matrix(0x4000, 16.0 / 9.0, 0.5, 250.0);
        let near = projection.project_point3(glam::Vec3::new(0.0, 0.0, -0.5));
        let far = projection.project_point3(glam::Vec3::new(0.0, 0.0, -250.0));
        assert!(near.z.abs() < 0.000001);
        assert!((far.z - 1.0).abs() < 0.000001);
        assert!(projection.project_point3(glam::Vec3::new(0.0, 1.0, -5.0)).y > 0.0);
    }

    #[test]
    fn recorded_scaling1_preserves_retained_native_branch() {
        let (half_x, half_y, numerator) = recording_angles(0x4000, 16.0 / 9.0);
        assert_eq!((half_x, half_y), (8192, 8478));
        assert_eq!(numerator.to_bits(), 0x3f36_a7f0);
        // Omitting the retained1.15 branch gives7372, a different projection.
        assert_ne!(half_y, (16384.0_f64 * 0.75 * 0.6) as u16);
        let matrix = recording_matrix(0x4000, 16.0 / 9.0, 0.1, 1000.0);
        assert!((matrix.x_axis.x - 0.7135).abs() < 0.00001);
        assert!((matrix.y_axis.y - 1.1832634).abs() < 0.00001);
        assert!((recording_vertical_fov_degrees(0x4000, 16.0 / 9.0) - 80.40366).abs() < 0.001);
        // Scaling1's primary vertical scale is independent of render aspect;
        // horizontal scaling carries its explicit aspect correction instead.
        assert_eq!(recording_angles(0x4000, 4.0 / 3.0).1, half_y);
    }
}
