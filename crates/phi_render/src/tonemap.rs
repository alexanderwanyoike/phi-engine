use glam::{UVec3, Vec3};
use phi_scene::Tonemap;

use crate::pbr_neutral_tonemap;

/// Bevy 0.18.1 includes this lookup table by Tomasz Stachowiak (MIT).
/// The engine data stores the decompressed RGB9E5 texels of the KTX2 file.
pub const TONY_LUT_SIZE: u32 = 48;
pub const TONY_LUT_BYTES: &[u8] = include_bytes!("../assets/tonemaps/tony_mc_mapface.rgb9e5");
pub const TONY_LUT_LICENSE: &str = include_str!("../assets/tonemaps/tony_mc_mapface.LICENSE-MIT");
pub const PBR_NEUTRAL_LICENSE: &str = include_str!("../assets/tonemaps/pbr_neutral.LICENSE-APACHE");

/// Applies a scene's tone mapping curve to linear, exposed RGB.
pub fn map_tone(color: Vec3, tonemap: Tonemap) -> Vec3 {
    match tonemap {
        Tonemap::Aces => aces(color),
        Tonemap::PbrNeutral => pbr_neutral_tonemap(color.max(Vec3::ZERO)),
        Tonemap::TonyMcMapface => tony_mc_mapface(color.max(Vec3::ZERO)),
    }
}

fn aces(x: Vec3) -> Vec3 {
    ((x * (x * 2.51 + Vec3::splat(0.03)))
        / (x * (x * 2.43 + Vec3::splat(0.59)) + Vec3::splat(0.14)))
    .clamp(Vec3::ZERO, Vec3::ONE)
}

// Bevy 0.18.1, tonemapping_shared.wgsl (MIT/Apache-2.0). The CPU samples
// the same 3D lookup table as the GPU, with trilinear interpolation.
fn tony_mc_mapface(color: Vec3) -> Vec3 {
    let last = TONY_LUT_SIZE - 1;
    let coordinate = (color / (color + Vec3::ONE)).clamp(Vec3::ZERO, Vec3::ONE) * last as f32;
    let lo = coordinate.floor().as_uvec3();
    let hi = (lo + UVec3::ONE).min(UVec3::splat(last));
    let t = coordinate - coordinate.floor();

    let lower = texel(lo.x, lo.y, lo.z)
        .lerp(texel(hi.x, lo.y, lo.z), t.x)
        .lerp(
            texel(lo.x, hi.y, lo.z).lerp(texel(hi.x, hi.y, lo.z), t.x),
            t.y,
        );
    let upper = texel(lo.x, lo.y, hi.z)
        .lerp(texel(hi.x, lo.y, hi.z), t.x)
        .lerp(
            texel(lo.x, hi.y, hi.z).lerp(texel(hi.x, hi.y, hi.z), t.x),
            t.y,
        );
    lower.lerp(upper, t.z)
}

fn texel(x: u32, y: u32, z: u32) -> Vec3 {
    let index = ((z * TONY_LUT_SIZE + y) * TONY_LUT_SIZE + x) as usize * 4;
    let packed = u32::from_le_bytes(
        TONY_LUT_BYTES[index..index + 4]
            .try_into()
            .expect("one RGB9E5 texel"),
    );
    let scale = 2.0_f32.powi((packed >> 27) as i32 - 24);
    Vec3::new(
        (packed & 511) as f32,
        ((packed >> 9) & 511) as f32,
        ((packed >> 18) & 511) as f32,
    ) * scale
}

/// Encodes a linear colour channel as an sRGB byte.
pub fn srgb_byte(linear: f32) -> u8 {
    let linear = linear.clamp(0.0, 1.0);
    let srgb = if linear <= 0.003_130_8 {
        linear * 12.92
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    };
    (srgb * 255.0).round() as u8
}
