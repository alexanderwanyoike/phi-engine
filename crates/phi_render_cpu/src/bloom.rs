use phi_core::Vec3;
use phi_render::{BLOOM_FILTER_RADIUS, FULL_BLOOM_FIRST_MIP_DIVISOR, FULL_BLOOM_MIP_COUNT};
use phi_scene::PostProcessSettings;

use crate::{hdr_image::HdrImage, CpuRenderError};

#[derive(Clone, Copy)]
struct Sample1D {
    i0: usize,
    i1: usize,
    t: f32,
}

impl Sample1D {
    #[inline(always)]
    fn new(coord: f32, len: u32) -> Self {
        let max_i = (len - 1) as f32;
        let p = (coord * len as f32 - 0.5).clamp(0.0, max_i);
        let i0 = p as usize;
        let i1 = (i0 + 1).min(len as usize - 1);
        Self {
            i0,
            i1,
            t: p - i0 as f32,
        }
    }

    #[inline(always)]
    fn sample_row(self, row: &[Vec3]) -> Vec3 {
        row[self.i0].lerp(row[self.i1], self.t)
    }
}

#[derive(Default)]
pub(crate) struct BloomScratch {
    mips: Vec<HdrImage>,
    /// Scratch buffer for separable horizontal filter passes.
    horiz_a: Vec<Vec3>,
    horiz_b: Vec<Vec3>,
    /// Reusable horizontal sample tables to avoid per-row clamp/index math.
    x_samples: Vec<Sample1D>,
}

impl BloomScratch {
    pub(crate) fn filtered<'a>(
        &'a mut self,
        scene: &HdrImage,
        settings: &PostProcessSettings,
        output_size: (u32, u32),
    ) -> Result<&'a HdrImage, CpuRenderError> {
        let (width, height) = output_size;
        let first_mip = (
            (width / FULL_BLOOM_FIRST_MIP_DIVISOR).max(1),
            (height / FULL_BLOOM_FIRST_MIP_DIVISOR).max(1),
        );
        self.ensure_mips(first_mip)?;

        // Sampling at output texel spacing keeps the glow width independent of the scene scale.
        let dx = 0.5 / width as f32;
        let dy = 0.5 / height as f32;
        let threshold = settings.bloom_threshold;
        let knee = settings.bloom_knee.max(0.0001);
        let two_knee = 2.0 * knee;
        let inv_four_knee = (4.0 * knee).recip();

        prefilter(
            scene,
            &mut self.mips[0],
            &mut self.horiz_a,
            &mut self.x_samples,
            dx,
            dy,
            threshold,
            knee,
            two_knee,
            inv_four_knee,
        );

        for index in 1..FULL_BLOOM_MIP_COUNT {
            let (upper, lower) = self.mips.split_at_mut(index);
            downsample(
                &upper[index - 1],
                &mut lower[0],
                &mut self.horiz_a,
                &mut self.horiz_b,
                &mut self.x_samples,
            );
        }

        for index in (1..FULL_BLOOM_MIP_COUNT).rev() {
            let (upper, lower) = self.mips.split_at_mut(index);
            upsample_add(
                &lower[0],
                &mut upper[index - 1],
                &mut self.horiz_a,
                &mut self.x_samples,
            );
        }

        Ok(&self.mips[0])
    }

    fn ensure_mips(&mut self, first_mip: (u32, u32)) -> Result<(), CpuRenderError> {
        let mut size = first_mip;
        for index in 0..FULL_BLOOM_MIP_COUNT {
            if let Some(mip) = self.mips.get_mut(index) {
                mip.resize(size.0, size.1)?;
            } else {
                self.mips.push(HdrImage::new(size.0, size.1)?);
            }
            size = ((size.0 / 2).max(1), (size.1 / 2).max(1));
        }
        Ok(())
    }
}

/// Separable 2x2 box prefilter `[0.5, 0.5] x [0.5, 0.5]` + soft bloom threshold.
#[allow(clippy::too_many_arguments)]
fn prefilter(
    scene: &HdrImage,
    dest: &mut HdrImage,
    horiz_tmp: &mut Vec<Vec3>,
    x_samples: &mut Vec<Sample1D>,
    dx: f32,
    dy: f32,
    threshold: f32,
    knee: f32,
    two_knee: f32,
    inv_four_knee: f32,
) {
    let dst_w = dest.width as usize;
    let src_w = scene.width as usize;
    let src_h = scene.height as usize;
    let inv_w = (dest.width as f32).recip();
    let inv_h = (dest.height as f32).recip();

    x_samples.clear();
    x_samples.reserve(dst_w * 2);
    for x in 0..dst_w {
        let u = (x as f32 + 0.5) * inv_w;
        x_samples.push(Sample1D::new(u - dx, scene.width));
        x_samples.push(Sample1D::new(u + dx, scene.width));
    }

    horiz_tmp.resize(dst_w * src_h, Vec3::ZERO);
    for sy in 0..src_h {
        let src_row = &scene.pixels[sy * src_w..(sy + 1) * src_w];
        let tmp_row = &mut horiz_tmp[sy * dst_w..(sy + 1) * dst_w];
        for (x, out) in tmp_row.iter_mut().enumerate() {
            let s0 = x_samples[x * 2];
            let s1 = x_samples[x * 2 + 1];
            *out = (s0.sample_row(src_row) + s1.sample_row(src_row)) * 0.5;
        }
    }

    for y in 0..dest.height as usize {
        let v = (y as f32 + 0.5) * inv_h;
        let sy_lo = Sample1D::new(v - dy, scene.height);
        let sy_hi = Sample1D::new(v + dy, scene.height);

        let lo_0 = &horiz_tmp[sy_lo.i0 * dst_w..(sy_lo.i0 + 1) * dst_w];
        let lo_1 = &horiz_tmp[sy_lo.i1 * dst_w..(sy_lo.i1 + 1) * dst_w];
        let hi_0 = &horiz_tmp[sy_hi.i0 * dst_w..(sy_hi.i0 + 1) * dst_w];
        let hi_1 = &horiz_tmp[sy_hi.i1 * dst_w..(sy_hi.i1 + 1) * dst_w];

        let row = &mut dest.pixels[y * dst_w..(y + 1) * dst_w];
        for x in 0..dst_w {
            let top = lo_0[x].lerp(lo_1[x], sy_lo.t);
            let bot = hi_0[x].lerp(hi_1[x], sy_hi.t);
            let average = (top + bot) * 0.5;
            row[x] = soft_threshold(
                average.max(Vec3::ZERO),
                threshold,
                knee,
                two_knee,
                inv_four_knee,
            );
        }
    }
}

#[inline(always)]
fn soft_threshold(
    color: Vec3,
    threshold: f32,
    knee: f32,
    two_knee: f32,
    inv_four_knee: f32,
) -> Vec3 {
    let bright = color.max_element();
    if bright <= threshold - knee {
        return Vec3::ZERO;
    }
    let soft = (bright - threshold + knee).clamp(0.0, two_knee);
    let contribution = (soft * soft * inv_four_knee).max(bright - threshold) / bright.max(0.0001);
    color * contribution.max(0.0)
}

/// Separable 13-tap Jimenez downsample decomposed into outer `[1, 2, 1]/4` at `±2` (weight 0.5)
/// plus inner `[1, 1]/2` at `±1` (weight 0.5).
fn downsample(
    source: &HdrImage,
    dest: &mut HdrImage,
    horiz_outer: &mut Vec<Vec3>,
    horiz_inner: &mut Vec<Vec3>,
    x_samples: &mut Vec<Sample1D>,
) {
    let dx = (source.width as f32).recip();
    let dy = (source.height as f32).recip();
    let dx2 = 2.0 * dx;
    let dy2 = 2.0 * dy;
    let dst_w = dest.width as usize;
    let src_w = source.width as usize;
    let src_h = source.height as usize;
    let inv_w = (dest.width as f32).recip();
    let inv_h = (dest.height as f32).recip();

    x_samples.clear();
    x_samples.reserve(dst_w * 5);
    for x in 0..dst_w {
        let u = (x as f32 + 0.5) * inv_w;
        x_samples.push(Sample1D::new(u - dx2, source.width));
        x_samples.push(Sample1D::new(u - dx, source.width));
        x_samples.push(Sample1D::new(u, source.width));
        x_samples.push(Sample1D::new(u + dx, source.width));
        x_samples.push(Sample1D::new(u + dx2, source.width));
    }

    horiz_outer.resize(dst_w * src_h, Vec3::ZERO);
    horiz_inner.resize(dst_w * src_h, Vec3::ZERO);
    for sy in 0..src_h {
        let src_row = &source.pixels[sy * src_w..(sy + 1) * src_w];
        let out_row = &mut horiz_outer[sy * dst_w..(sy + 1) * dst_w];
        let in_row = &mut horiz_inner[sy * dst_w..(sy + 1) * dst_w];
        for x in 0..dst_w {
            let base = x * 5;
            let xm2 = x_samples[base].sample_row(src_row);
            let xm1 = x_samples[base + 1].sample_row(src_row);
            let x0 = x_samples[base + 2].sample_row(src_row);
            let xp1 = x_samples[base + 3].sample_row(src_row);
            let xp2 = x_samples[base + 4].sample_row(src_row);
            out_row[x] = (xm2 + x0 * 2.0 + xp2) * 0.25;
            in_row[x] = (xm1 + xp1) * 0.5;
        }
    }

    for y in 0..dest.height as usize {
        let v = (y as f32 + 0.5) * inv_h;
        let ym2 = Sample1D::new(v - dy2, source.height);
        let ym1 = Sample1D::new(v - dy, source.height);
        let y0 = Sample1D::new(v, source.height);
        let yp1 = Sample1D::new(v + dy, source.height);
        let yp2 = Sample1D::new(v + dy2, source.height);

        let om2_0 = &horiz_outer[ym2.i0 * dst_w..(ym2.i0 + 1) * dst_w];
        let om2_1 = &horiz_outer[ym2.i1 * dst_w..(ym2.i1 + 1) * dst_w];
        let o0_0 = &horiz_outer[y0.i0 * dst_w..(y0.i0 + 1) * dst_w];
        let o0_1 = &horiz_outer[y0.i1 * dst_w..(y0.i1 + 1) * dst_w];
        let op2_0 = &horiz_outer[yp2.i0 * dst_w..(yp2.i0 + 1) * dst_w];
        let op2_1 = &horiz_outer[yp2.i1 * dst_w..(yp2.i1 + 1) * dst_w];

        let im1_0 = &horiz_inner[ym1.i0 * dst_w..(ym1.i0 + 1) * dst_w];
        let im1_1 = &horiz_inner[ym1.i1 * dst_w..(ym1.i1 + 1) * dst_w];
        let ip1_0 = &horiz_inner[yp1.i0 * dst_w..(yp1.i0 + 1) * dst_w];
        let ip1_1 = &horiz_inner[yp1.i1 * dst_w..(yp1.i1 + 1) * dst_w];

        let dst_row = &mut dest.pixels[y * dst_w..(y + 1) * dst_w];
        for x in 0..dst_w {
            let outer = (om2_0[x].lerp(om2_1[x], ym2.t)
                + o0_0[x].lerp(o0_1[x], y0.t) * 2.0
                + op2_0[x].lerp(op2_1[x], yp2.t))
                * 0.125;
            let inner = (im1_0[x].lerp(im1_1[x], ym1.t) + ip1_0[x].lerp(ip1_1[x], yp1.t)) * 0.25;
            dst_row[x] = (outer + inner).max(Vec3::ZERO);
        }
    }
}

/// Separable 3x3 tent upsample `[1, 2, 1] x [1, 2, 1] / 16` matching the 9-tap bilinear filter.
fn upsample_add(
    source: &HdrImage,
    target: &mut HdrImage,
    horiz_tmp: &mut Vec<Vec3>,
    x_samples: &mut Vec<Sample1D>,
) {
    let dx = BLOOM_FILTER_RADIUS / source.width as f32;
    let dy = BLOOM_FILTER_RADIUS / source.height as f32;
    let dst_w = target.width as usize;
    let src_w = source.width as usize;
    let src_h = source.height as usize;
    let inv_w = (target.width as f32).recip();
    let inv_h = (target.height as f32).recip();

    // Pass 1: Horizontal `[1, 2, 1] / 4` into `dst_w x src_h`.
    x_samples.clear();
    x_samples.reserve(dst_w * 3);
    for x in 0..dst_w {
        let u = (x as f32 + 0.5) * inv_w;
        x_samples.push(Sample1D::new(u - dx, source.width));
        x_samples.push(Sample1D::new(u, source.width));
        x_samples.push(Sample1D::new(u + dx, source.width));
    }

    horiz_tmp.resize(dst_w * src_h, Vec3::ZERO);
    for sy in 0..src_h {
        let src_row = &source.pixels[sy * src_w..(sy + 1) * src_w];
        let tmp_row = &mut horiz_tmp[sy * dst_w..(sy + 1) * dst_w];
        for (x, out) in tmp_row.iter_mut().enumerate() {
            let base = x * 3;
            let left = x_samples[base].sample_row(src_row);
            let mid = x_samples[base + 1].sample_row(src_row);
            let right = x_samples[base + 2].sample_row(src_row);
            *out = (left + mid * 2.0 + right) * 0.25;
        }
    }

    // Pass 2: Vertical `[1, 2, 1] / 4` from `horiz_tmp` into `target`.
    for y in 0..target.height as usize {
        let v = (y as f32 + 0.5) * inv_h;
        let ym1 = Sample1D::new(v - dy, source.height);
        let y0 = Sample1D::new(v, source.height);
        let yp1 = Sample1D::new(v + dy, source.height);

        let m1_0 = &horiz_tmp[ym1.i0 * dst_w..(ym1.i0 + 1) * dst_w];
        let m1_1 = &horiz_tmp[ym1.i1 * dst_w..(ym1.i1 + 1) * dst_w];
        let c_0 = &horiz_tmp[y0.i0 * dst_w..(y0.i0 + 1) * dst_w];
        let c_1 = &horiz_tmp[y0.i1 * dst_w..(y0.i1 + 1) * dst_w];
        let p1_0 = &horiz_tmp[yp1.i0 * dst_w..(yp1.i0 + 1) * dst_w];
        let p1_1 = &horiz_tmp[yp1.i1 * dst_w..(yp1.i1 + 1) * dst_w];

        let dst_row = &mut target.pixels[y * dst_w..(y + 1) * dst_w];
        for x in 0..dst_w {
            let top = m1_0[x].lerp(m1_1[x], ym1.t);
            let mid = c_0[x].lerp(c_1[x], y0.t);
            let bot = p1_0[x].lerp(p1_1[x], yp1.t);
            dst_row[x] += (top + mid * 2.0 + bot) * 0.25;
        }
    }
}
