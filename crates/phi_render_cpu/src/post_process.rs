use phi_core::Vec3;
use phi_scene::PostProcessSettings;
use tiny_skia::Pixmap;

use crate::{bloom, hdr_image::HdrImage, CpuRenderError};

pub(crate) fn picture(
    scene: &HdrImage,
    settings: &PostProcessSettings,
    output_size: (u32, u32),
) -> Result<Pixmap, CpuRenderError> {
    let bloom = settings
        .bloom_enabled
        .then(|| bloom::filtered(scene, settings, output_size))
        .transpose()?;
    let mut picture = Pixmap::new(scene.width, scene.height).ok_or(CpuRenderError::TargetSize {
        width: scene.width,
        height: scene.height,
    })?;
    for (index, pixel) in picture
        .data_mut()
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .enumerate()
    {
        let x = (index % scene.width as usize) as u32;
        let y = (index / scene.width as usize) as u32;
        let (u, v) = scene.uv(x, y);
        let mut color = scene.at(x, y);
        if let Some(bloom) = &bloom {
            color += bloom.sample(u, v) * settings.bloom_intensity;
        }
        let color = tone_and_grade(color, u, v, settings);
        pixel.copy_from_slice(&[
            srgb_byte(color.x),
            srgb_byte(color.y),
            srgb_byte(color.z),
            255,
        ]);
    }
    Ok(picture)
}

// The Narkowicz ACES curve and color grading use the same formulas as the GPU shaders.
fn tone_and_grade(hdr: Vec3, u: f32, v: f32, settings: &PostProcessSettings) -> Vec3 {
    let x = hdr * settings.exposure;
    let mut color = ((x * (x * 2.51 + Vec3::splat(0.03)))
        / (x * (x * 2.43 + Vec3::splat(0.59)) + Vec3::splat(0.14)))
    .clamp(Vec3::ZERO, Vec3::ONE);
    let luma = Vec3::new(0.2126, 0.7152, 0.0722);
    let saturation = color.max_element() - color.min_element();
    color = Vec3::splat(color.dot(luma)).lerp(color, 1.0 + settings.vibrance * (1.0 - saturation));
    color = Vec3::splat(color.dot(luma)).lerp(color, settings.saturation);
    color = ((color - Vec3::splat(0.5)) * settings.contrast + Vec3::splat(0.5))
        .clamp(Vec3::ZERO, Vec3::ONE);
    let vignette = (1.0
        - (((u * 2.0 - 1.0).powi(2) + (v * 2.0 - 1.0).powi(2)) * settings.vignette))
        .clamp(0.0, 1.0);
    color * vignette
}

fn srgb_byte(linear: f32) -> u8 {
    let linear = linear.clamp(0.0, 1.0);
    let srgb = if linear <= 0.003_130_8 {
        linear * 12.92
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    };
    (srgb * 255.0).round() as u8
}
