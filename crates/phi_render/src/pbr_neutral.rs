use phi_core::Vec3;

/// Maps a linear Rec. 709 color to the display range.
/// KhronosGroup/ToneMapping, PBR_Neutral/pbrNeutral.glsl at f5dc101149fc5c85c0f9852fe2ba438853e8a7d1, Apache-2.0.
pub fn pbr_neutral_tonemap(mut color: Vec3) -> Vec3 {
    const START_COMPRESSION: f32 = 0.8 - 0.04;
    const DESATURATION: f32 = 0.15;

    let x = color.min_element();
    let offset = if x < 0.08 { x - 6.25 * x * x } else { 0.04 };
    color -= Vec3::splat(offset);

    let peak = color.max_element();
    if peak < START_COMPRESSION {
        return color;
    }

    let d = 1.0 - START_COMPRESSION;
    let new_peak = 1.0 - d * d / (peak + d - START_COMPRESSION);
    color *= new_peak / peak;
    let g = 1.0 - 1.0 / (DESATURATION * (peak - new_peak) + 1.0);
    color.lerp(Vec3::splat(new_peak), g)
}
