use std::sync::OnceLock;

use phi_core::Vec3;
use phi_render::{TONY_LUT_BYTES, TONY_LUT_SIZE};
use phi_scene::{PostProcessSettings, Tonemap};
use tiny_skia::Pixmap;

use crate::{bloom::BloomScratch, hdr_image::HdrImage, CpuRenderError};

const SRGB_LUT_STEPS: usize = 4096;

#[derive(Default)]
pub(crate) struct PostProcess {
    bloom: BloomScratch,
    picture: Option<Pixmap>,
}

impl PostProcess {
    pub(crate) fn picture<'a>(
        &'a mut self,
        scene: &HdrImage,
        settings: &PostProcessSettings,
        output_size: (u32, u32),
    ) -> Result<&'a Pixmap, CpuRenderError> {
        let bloom = settings
            .bloom_enabled
            .then(|| self.bloom.filtered(scene, settings, output_size))
            .transpose()?;

        let needs_alloc = self
            .picture
            .as_ref()
            .is_none_or(|p| p.width() != scene.width || p.height() != scene.height);
        if needs_alloc {
            let pixmap =
                Pixmap::new(scene.width, scene.height).ok_or(CpuRenderError::TargetSize {
                    width: scene.width,
                    height: scene.height,
                })?;
            self.picture = Some(pixmap);
        }
        let picture = self.picture.as_mut().expect("allocated scene pixmap");
        let srgb_lut = srgb_lut();
        let tony_lut = (settings.tonemap == Tonemap::TonyMcMapface).then(tony_lut);

        let width = scene.width as usize;
        let inv_w = (scene.width as f32).recip();
        let inv_h = (scene.height as f32).recip();
        let bloom_intensity = settings.bloom_intensity;
        let has_vignette = settings.vignette != 0.0;
        let pixels = picture.data_mut().as_chunks_mut::<4>().0;

        let same_size_bloom =
            bloom.is_some_and(|b| b.width == scene.width && b.height == scene.height);

        for y in 0..scene.height as usize {
            let v = (y as f32 + 0.5) * inv_h;
            let vy2 = (v * 2.0 - 1.0).powi(2);
            let row_start = y * width;
            let src_row = &scene.pixels[row_start..row_start + width];
            let dst_row = &mut pixels[row_start..row_start + width];

            if same_size_bloom {
                let bloom_row = &bloom.expect("bloom").pixels[row_start..row_start + width];
                for x in 0..width {
                    let hdr = src_row[x] + bloom_row[x] * bloom_intensity;
                    let mut c = tone_and_grade(hdr, settings, tony_lut);
                    if has_vignette {
                        let u = (x as f32 + 0.5) * inv_w;
                        let ux = u * 2.0 - 1.0;
                        let vignette = (1.0 - (ux * ux + vy2) * settings.vignette).clamp(0.0, 1.0);
                        c *= vignette;
                    }
                    dst_row[x] = [
                        srgb_byte_fast(c.x, srgb_lut),
                        srgb_byte_fast(c.y, srgb_lut),
                        srgb_byte_fast(c.z, srgb_lut),
                        255,
                    ];
                }
            } else {
                for x in 0..width {
                    let u = (x as f32 + 0.5) * inv_w;
                    let mut hdr = src_row[x];
                    if let Some(bloom) = bloom {
                        hdr += bloom.sample(u, v) * bloom_intensity;
                    }
                    let mut c = tone_and_grade(hdr, settings, tony_lut);
                    if has_vignette {
                        let ux = u * 2.0 - 1.0;
                        let vignette = (1.0 - (ux * ux + vy2) * settings.vignette).clamp(0.0, 1.0);
                        c *= vignette;
                    }
                    dst_row[x] = [
                        srgb_byte_fast(c.x, srgb_lut),
                        srgb_byte_fast(c.y, srgb_lut),
                        srgb_byte_fast(c.z, srgb_lut),
                        255,
                    ];
                }
            }
        }
        Ok(picture)
    }
}

// Tone mapping and color grading use the same formulas as the GPU shaders.
#[inline(always)]
fn tone_and_grade(hdr: Vec3, settings: &PostProcessSettings, tony_lut: Option<&[Vec3]>) -> Vec3 {
    let exposed = hdr * settings.exposure;
    let mut color = if let Some(lut) = tony_lut {
        sample_tony_lut(exposed.max(Vec3::ZERO), lut)
    } else {
        phi_render::map_tone(exposed, settings.tonemap)
    };
    let luma = Vec3::new(0.2126, 0.7152, 0.0722);
    let saturation = color.max_element() - color.min_element();
    color = Vec3::splat(color.dot(luma)).lerp(color, 1.0 + settings.vibrance * (1.0 - saturation));
    color = Vec3::splat(color.dot(luma)).lerp(color, settings.saturation);
    ((color - Vec3::splat(0.5)) * settings.contrast + Vec3::splat(0.5)).clamp(Vec3::ZERO, Vec3::ONE)
}

fn tony_lut() -> &'static [Vec3] {
    static LUT: OnceLock<Box<[Vec3]>> = OnceLock::new();
    LUT.get_or_init(|| {
        let count = (TONY_LUT_SIZE as usize).pow(3);
        let mut table = Vec::with_capacity(count);
        for index in 0..count {
            let byte = index * 4;
            let packed = u32::from_le_bytes([
                TONY_LUT_BYTES[byte],
                TONY_LUT_BYTES[byte + 1],
                TONY_LUT_BYTES[byte + 2],
                TONY_LUT_BYTES[byte + 3],
            ]);
            let scale = 2.0_f32.powi((packed >> 27) as i32 - 24);
            table.push(
                Vec3::new(
                    (packed & 511) as f32,
                    ((packed >> 9) & 511) as f32,
                    ((packed >> 18) & 511) as f32,
                ) * scale,
            );
        }
        table.into_boxed_slice()
    })
}

#[inline(always)]
fn sample_tony_lut(color: Vec3, lut: &[Vec3]) -> Vec3 {
    const N: usize = TONY_LUT_SIZE as usize;
    const N2: usize = N * N;
    const LAST: usize = N - 1;
    const LAST_F: f32 = LAST as f32;

    let coordinate = (color / (color + Vec3::ONE)).clamp(Vec3::ZERO, Vec3::ONE) * LAST_F;
    let x0 = coordinate.x as usize;
    let y0 = coordinate.y as usize;
    let z0 = coordinate.z as usize;
    let x1 = (x0 + 1).min(LAST);
    let y1 = (y0 + 1).min(LAST);
    let z1 = (z0 + 1).min(LAST);
    let tx = coordinate.x - x0 as f32;
    let ty = coordinate.y - y0 as f32;
    let tz = coordinate.z - z0 as f32;

    let z0_off = z0 * N2;
    let z1_off = z1 * N2;
    let y0_off = y0 * N;
    let y1_off = y1 * N;

    let c000 = lut[z0_off + y0_off + x0];
    let c100 = lut[z0_off + y0_off + x1];
    let c010 = lut[z0_off + y1_off + x0];
    let c110 = lut[z0_off + y1_off + x1];
    let lower = c000.lerp(c100, tx).lerp(c010.lerp(c110, tx), ty);

    let c001 = lut[z1_off + y0_off + x0];
    let c101 = lut[z1_off + y0_off + x1];
    let c011 = lut[z1_off + y1_off + x0];
    let c111 = lut[z1_off + y1_off + x1];
    let upper = c001.lerp(c101, tx).lerp(c011.lerp(c111, tx), ty);

    lower.lerp(upper, tz)
}

fn srgb_lut() -> &'static [u8; SRGB_LUT_STEPS + 1] {
    static LUT: OnceLock<[u8; SRGB_LUT_STEPS + 1]> = OnceLock::new();
    LUT.get_or_init(|| {
        std::array::from_fn(|i| {
            let root = i as f32 / SRGB_LUT_STEPS as f32;
            let linear = root * root;
            exact_srgb_byte(linear)
        })
    })
}

fn exact_srgb_byte(linear: f32) -> u8 {
    let linear = linear.clamp(0.0, 1.0);
    let srgb = if linear <= 0.003_130_8 {
        linear * 12.92
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    };
    (srgb * 255.0).round() as u8
}

#[inline(always)]
fn srgb_byte_fast(linear: f32, lut: &[u8; SRGB_LUT_STEPS + 1]) -> u8 {
    if linear <= 0.0 {
        return 0;
    }
    if linear >= 1.0 {
        return 255;
    }
    if linear <= 0.003_130_8 {
        return (linear * (12.92 * 255.0)).round() as u8;
    }
    let index = (linear.sqrt() * SRGB_LUT_STEPS as f32 + 0.5) as usize;
    lut[index.min(SRGB_LUT_STEPS)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fast_srgb_lut_matches_exact_srgb_within_one_lsb() {
        let lut = srgb_lut();
        for i in 0..=10_000 {
            let linear = i as f32 / 10_000.0;
            let exact = exact_srgb_byte(linear);
            let fast = srgb_byte_fast(linear, lut);
            assert!(
                exact.abs_diff(fast) <= 1,
                "linear={linear}: exact={exact}, fast={fast}"
            );
        }
    }

    #[test]
    fn cached_tony_lut_matches_phi_render_map_tone() {
        let lut = tony_lut();
        for &c in &[
            Vec3::ZERO,
            Vec3::splat(0.18),
            Vec3::new(1.5, 0.4, 3.2),
            Vec3::new(10.0, 0.01, 0.5),
            Vec3::splat(50.0),
        ] {
            let expected = phi_render::map_tone(c, Tonemap::TonyMcMapface);
            let actual = sample_tony_lut(c.max(Vec3::ZERO), lut);
            assert!(
                (expected - actual).length() < 1e-6,
                "c={c}: {expected} vs {actual}"
            );
        }
    }
}
