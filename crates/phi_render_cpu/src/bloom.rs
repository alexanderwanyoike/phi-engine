use phi_core::Vec3;
use phi_scene::PostProcessSettings;

use crate::{hdr_image::HdrImage, CpuRenderError};

// The Full shader's 5-level soft-knee, 13-tap downsample and 9-tap additive tent.
const MIP_COUNT: usize = 5;
const FILTER_RADIUS: f32 = 1.25;

pub(crate) fn filtered(
    scene: &HdrImage,
    settings: &PostProcessSettings,
) -> Result<HdrImage, CpuRenderError> {
    let mut mips = Vec::with_capacity(MIP_COUNT);
    mips.push(downsample(scene, |source, u, v| {
        let dx = 0.5 / source.width as f32;
        let dy = 0.5 / source.height as f32;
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
    for index in 1..MIP_COUNT {
        mips.push(downsample(&mips[index - 1], filter_down)?);
    }
    for index in (1..MIP_COUNT).rev() {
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

fn downsample(
    image: &HdrImage,
    sample: impl Fn(&HdrImage, f32, f32) -> Vec3,
) -> Result<HdrImage, CpuRenderError> {
    let mut dest = HdrImage::new((image.width / 2).max(1), (image.height / 2).max(1))?;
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
    let dx = FILTER_RADIUS / source.width as f32;
    let dy = FILTER_RADIUS / source.height as f32;
    let sample = |x, y| source.sample(u + x * dx, v + y * dy);
    let corners = sample(-1.0, -1.0) + sample(1.0, -1.0) + sample(-1.0, 1.0) + sample(1.0, 1.0);
    let edges = sample(0.0, -1.0) + sample(-1.0, 0.0) + sample(1.0, 0.0) + sample(0.0, 1.0);
    (sample(0.0, 0.0) * 4.0 + edges * 2.0 + corners) / 16.0
}
