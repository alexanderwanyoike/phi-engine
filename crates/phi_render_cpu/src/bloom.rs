use phi_core::Vec3;
use phi_render::{BLOOM_FILTER_RADIUS, FULL_BLOOM_FIRST_MIP_DIVISOR, FULL_BLOOM_MIP_COUNT};
use phi_scene::PostProcessSettings;

use crate::{hdr_image::HdrImage, CpuRenderError};

pub(crate) fn filtered(
    scene: &HdrImage,
    settings: &PostProcessSettings,
    output_size: (u32, u32),
) -> Result<HdrImage, CpuRenderError> {
    let (width, height) = output_size;
    let first_mip = (
        (width / FULL_BLOOM_FIRST_MIP_DIVISOR).max(1),
        (height / FULL_BLOOM_FIRST_MIP_DIVISOR).max(1),
    );
    // Sampling at output texel spacing keeps the glow width independent of the scene scale.
    let dx = 0.5 / width as f32;
    let dy = 0.5 / height as f32;
    let mut mips = Vec::with_capacity(FULL_BLOOM_MIP_COUNT);
    mips.push(resample(scene, first_mip, |source, u, v| {
        let average = (source.sample(u - dx, v - dy)
            + source.sample(u + dx, v - dy)
            + source.sample(u - dx, v + dy)
            + source.sample(u + dx, v + dy))
            * 0.25;
        soft_threshold(
            average.max(Vec3::ZERO),
            settings.bloom_threshold,
            settings.bloom_knee,
        )
    })?);
    for index in 1..FULL_BLOOM_MIP_COUNT {
        let source = &mips[index - 1];
        let next_mip = ((source.width / 2).max(1), (source.height / 2).max(1));
        mips.push(resample(source, next_mip, filter_down)?);
    }
    for index in (1..FULL_BLOOM_MIP_COUNT).rev() {
        let (upper, lower) = mips.split_at_mut(index);
        let target = &mut upper[index - 1];
        let source = &lower[0];
        for y in 0..target.height {
            for x in 0..target.width {
                let (u, v) = target.uv(x, y);
                target.set(x, y, target.at(x, y) + filter_up(source, u, v));
            }
        }
    }
    Ok(mips.remove(0))
}

fn soft_threshold(color: Vec3, threshold: f32, knee: f32) -> Vec3 {
    let bright = color.max_element();
    let knee = knee.max(0.0001);
    let soft = (bright - threshold + knee).clamp(0.0, 2.0 * knee);
    let contribution = (soft * soft / (4.0 * knee)).max(bright - threshold) / bright.max(0.0001);
    color * contribution.max(0.0)
}

fn resample(
    image: &HdrImage,
    size: (u32, u32),
    sample: impl Fn(&HdrImage, f32, f32) -> Vec3,
) -> Result<HdrImage, CpuRenderError> {
    let mut dest = HdrImage::new(size.0, size.1)?;
    for y in 0..dest.height {
        for x in 0..dest.width {
            let (u, v) = dest.uv(x, y);
            dest.set(x, y, sample(image, u, v));
        }
    }
    Ok(dest)
}

fn filter_down(source: &HdrImage, u: f32, v: f32) -> Vec3 {
    let dx = 1.0 / source.width as f32;
    let dy = 1.0 / source.height as f32;
    let sample = |x, y| source.sample(u + x * dx, v + y * dy);
    let corners = sample(-2.0, -2.0) + sample(2.0, -2.0) + sample(-2.0, 2.0) + sample(2.0, 2.0);
    let edges = sample(0.0, -2.0) + sample(-2.0, 0.0) + sample(2.0, 0.0) + sample(0.0, 2.0);
    let inner = sample(-1.0, -1.0) + sample(1.0, -1.0) + sample(-1.0, 1.0) + sample(1.0, 1.0);
    (sample(0.0, 0.0) * 0.125 + corners * 0.03125 + edges * 0.0625 + inner * 0.125).max(Vec3::ZERO)
}

fn filter_up(source: &HdrImage, u: f32, v: f32) -> Vec3 {
    let dx = BLOOM_FILTER_RADIUS / source.width as f32;
    let dy = BLOOM_FILTER_RADIUS / source.height as f32;
    let sample = |x, y| source.sample(u + x * dx, v + y * dy);
    let corners = sample(-1.0, -1.0) + sample(1.0, -1.0) + sample(-1.0, 1.0) + sample(1.0, 1.0);
    let edges = sample(0.0, -1.0) + sample(-1.0, 0.0) + sample(1.0, 0.0) + sample(0.0, 1.0);
    (sample(0.0, 0.0) * 4.0 + edges * 2.0 + corners) / 16.0
}
