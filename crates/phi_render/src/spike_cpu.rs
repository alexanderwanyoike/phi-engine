//! SPIKE (renderer choice spike, never merged): a CPU renderer for the Basic level, to measure
//! its frame time. It draws the 3D meshes of the world with a z-buffer and per-vertex light
//! (Gouraud), the sky gradient, a quarter resolution bloom, the ACES tonemap and colour grade of
//! `postprocess.wgsl`, and the interface shapes and text. It has one thread, as a web page has.
//!
//! The look is simpler than the GPU path: no specular light and no grid. Large triangles are
//! cut into small ones, so that the point light pools still show with light at the vertices.

use std::collections::HashMap;

use glam::{Mat4, Vec3, Vec4};
use phi_core::{Transform3D, World};
use phi_scene::{Camera3D, DirectionalLight, Mesh3D, MeshShape3D, PointLight, PostProcessSettings};
use phi_ui::{ShapeKind, UiDrawList, UiFonts, UiLayout};

use crate::mesh_gen::{generate_primitive, MeshData};

/// The longest triangle edge in world units before the renderer cuts the triangle.
const MAX_EDGE: f32 = 3.0;
const BLOOM_DIV: usize = 4;

#[derive(Clone, Copy)]
struct LitVertex {
    world: Vec3,
    color: Vec3,
}

#[derive(Clone, Copy)]
struct ScreenVertex {
    x: f32,
    y: f32,
    z: f32,
    color: Vec3,
}

struct Light {
    pos: Vec3,
    radius: f32,
    color: Vec3,
}

/// Times of the parts of the last frame, in milliseconds.
#[derive(Debug, Clone, Copy, Default)]
pub struct CpuFrameTimes {
    pub geometry_ms: f64,
    pub raster_ms: f64,
    pub post_ms: f64,
    pub ui_ms: f64,
    pub present_ms: f64,
    pub triangles: usize,
}

pub struct CpuRenderer {
    width: usize,
    height: usize,
    hdr: Vec<Vec3>,
    depth: Vec<f32>,
    /// 0RGB pixels, the format of softbuffer. The web build turns them into RGBA.
    pub pixels: Vec<u32>,
    bloom_a: Vec<Vec3>,
    bloom_b: Vec<Vec3>,
    meshes: HashMap<MeshShape3D, MeshData>,
    srgb_lut: Vec<u8>,
    aces_lut: Vec<f32>,
    swash: cosmic_text::SwashCache,
    pub bloom: bool,
    pub times: CpuFrameTimes,
}

impl CpuRenderer {
    pub fn new(width: u32, height: u32) -> Self {
        let mut renderer = Self {
            width: 0,
            height: 0,
            hdr: Vec::new(),
            depth: Vec::new(),
            pixels: Vec::new(),
            bloom_a: Vec::new(),
            bloom_b: Vec::new(),
            meshes: HashMap::new(),
            srgb_lut: (0..4096)
                .map(|i| {
                    let l = i as f32 / 4095.0;
                    let s = if l <= 0.003_130_8 {
                        l * 12.92
                    } else {
                        1.055 * l.powf(1.0 / 2.4) - 0.055
                    };
                    (s * 255.0 + 0.5) as u8
                })
                .collect(),
            aces_lut: Vec::new(),
            swash: cosmic_text::SwashCache::new(),
            bloom: true,
            times: CpuFrameTimes::default(),
        };
        renderer.resize(width, height);
        renderer
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.width = width.max(1) as usize;
        self.height = height.max(1) as usize;
        let n = self.width * self.height;
        self.hdr = vec![Vec3::ZERO; n];
        self.depth = vec![f32::INFINITY; n];
        self.pixels = vec![0; n];
        let bn = self.width.div_ceil(BLOOM_DIV) * self.height.div_ceil(BLOOM_DIV);
        self.bloom_a = vec![Vec3::ZERO; bn];
        self.bloom_b = vec![Vec3::ZERO; bn];
    }

    pub fn size(&self) -> (u32, u32) {
        (self.width as u32, self.height as u32)
    }

    pub fn render(&mut self, world: &mut World) {
        let clock = Clock::start();
        let cam = world.get_resource::<Camera3D>().copied().unwrap_or_default();
        let sun = world
            .get_resource::<DirectionalLight>()
            .copied()
            .unwrap_or_default();
        let pp = world
            .get_resource::<PostProcessSettings>()
            .copied()
            .unwrap_or_default();
        let (w, h) = (self.width, self.height);
        let aspect = w as f32 / h as f32;
        let view_proj = Mat4::perspective_rh(
            cam.fov_y_degrees.to_radians(),
            aspect,
            cam.near,
            cam.far,
        ) * Mat4::look_at_rh(cam.position, cam.target, cam.up);

        // Sky gradient, as sky3d.wgsl, and a clear depth.
        let zenith = Vec3::new(cam.sky_zenith.r, cam.sky_zenith.g, cam.sky_zenith.b);
        let horizon = Vec3::new(cam.sky_horizon.r, cam.sky_horizon.g, cam.sky_horizon.b);
        for y in 0..h {
            let v = (y as f32 + 0.5) / h as f32;
            let t = (1.0 - v).clamp(0.0, 1.0).powf(0.65);
            let band = (-(v - 0.52).abs() * 7.5).exp();
            let col = horizon.lerp(zenith, t) + Vec3::new(0.24, 0.08, 0.36) * band * 0.45;
            self.hdr[y * w..(y + 1) * w].fill(col);
        }
        self.depth.fill(f32::INFINITY);

        let lights: Vec<Light> = world
            .query::<PointLight>()
            .into_iter()
            .filter(|(_, pl)| pl.intensity > 0.0)
            .filter_map(|(e, pl)| {
                world.get_component::<Transform3D>(e).map(|tr| Light {
                    pos: tr.position,
                    radius: pl.radius.max(0.5),
                    color: Vec3::new(pl.color.r, pl.color.g, pl.color.b) * pl.intensity,
                })
            })
            .collect();
        let sun_l = -sun.direction.normalize_or_zero();
        let sun_rad = Vec3::new(sun.color.r, sun.color.g, sun.color.b) * sun.intensity;
        let sky_amb = Vec3::new(sun.sky_ambient.r, sun.sky_ambient.g, sun.sky_ambient.b);
        let ground_amb = Vec3::new(
            sun.ground_ambient.r,
            sun.ground_ambient.g,
            sun.ground_ambient.b,
        );
        let fog_color = Vec3::new(0.06, 0.05, 0.14);
        let shade = |p: Vec3, n: Vec3, albedo: Vec3, emissive: Vec3| -> Vec3 {
            let inv_pi = std::f32::consts::FRAC_1_PI;
            let mut lo = albedo * inv_pi * sun_rad * n.dot(sun_l).max(0.0);
            for light in &lights {
                let to = light.pos - p;
                let dist = to.length();
                if dist < light.radius {
                    let l = to / dist.max(0.001);
                    let f = (1.0 - (dist / light.radius).powi(2)).clamp(0.0, 1.0);
                    let att = f * f / (1.0 + dist * dist * 0.12);
                    lo += albedo * inv_pi * light.color * att * n.dot(l).max(0.0);
                }
            }
            let hemi = ground_amb.lerp(sky_amb, (n.y * 0.5 + 0.5).clamp(0.0, 1.0));
            let color = hemi * albedo + lo + emissive;
            let fog_t = 1.0 - (-(cam.position - p).length() * 0.016).exp();
            color.lerp(fog_color, (fog_t * 0.55).clamp(0.0, 0.65))
        };

        let mut tris: Vec<[LitVertex; 3]> = Vec::new();
        let meshes: Vec<(Mesh3D, Mat4)> = world
            .query::<Mesh3D>()
            .into_iter()
            .filter(|(_, m)| m.visible)
            .filter_map(|(e, m)| {
                world
                    .get_component::<Transform3D>(e)
                    .map(|tr| (*m, tr.matrix()))
            })
            .collect();
        let mut work: Vec<(Vec3, Vec3, Vec3, Vec3, Vec3, Vec3)> = Vec::new();
        for (mesh, model) in &meshes {
            let data = self
                .meshes
                .entry(mesh.shape)
                .or_insert_with(|| generate_primitive(mesh.shape));
            let normal_mat = model.inverse().transpose();
            let m = &mesh.material;
            let albedo = Vec3::new(m.albedo.r, m.albedo.g, m.albedo.b);
            let emissive = Vec3::new(m.emissive.r, m.emissive.g, m.emissive.b) * m.emissive_strength;
            let world_v: Vec<(Vec3, Vec3)> = data
                .vertices
                .iter()
                .map(|v| {
                    let p = model.transform_point3(Vec3::from(v.position));
                    let n = normal_mat
                        .transform_vector3(Vec3::from(v.normal))
                        .normalize_or_zero();
                    (p, n)
                })
                .collect();
            for idx in data.indices.chunks_exact(3) {
                let (a, b, c) = (
                    world_v[idx[0] as usize],
                    world_v[idx[1] as usize],
                    world_v[idx[2] as usize],
                );
                work.clear();
                work.push((a.0, a.1, b.0, b.1, c.0, c.1));
                while let Some((p0, n0, p1, n1, p2, n2)) = work.pop() {
                    let longest = (p0 - p1)
                        .length_squared()
                        .max((p1 - p2).length_squared())
                        .max((p2 - p0).length_squared());
                    if longest > MAX_EDGE * MAX_EDGE {
                        let (m01, m12, m20) = ((p0 + p1) * 0.5, (p1 + p2) * 0.5, (p2 + p0) * 0.5);
                        let (k01, k12, k20) = (
                            (n0 + n1).normalize_or_zero(),
                            (n1 + n2).normalize_or_zero(),
                            (n2 + n0).normalize_or_zero(),
                        );
                        work.push((p0, n0, m01, k01, m20, k20));
                        work.push((m01, k01, p1, n1, m12, k12));
                        work.push((m20, k20, m12, k12, p2, n2));
                        work.push((m01, k01, m12, k12, m20, k20));
                    } else {
                        tris.push([
                            LitVertex { world: p0, color: shade(p0, n0, albedo, emissive) },
                            LitVertex { world: p1, color: shade(p1, n1, albedo, emissive) },
                            LitVertex { world: p2, color: shade(p2, n2, albedo, emissive) },
                        ]);
                    }
                }
            }
        }
        self.times.triangles = tris.len();
        self.times.geometry_ms = clock.lap();

        let (wf, hf) = (w as f32, h as f32);
        for tri in &tris {
            let mut sv = [ScreenVertex { x: 0.0, y: 0.0, z: 0.0, color: Vec3::ZERO }; 3];
            let mut behind = false;
            for (i, v) in tri.iter().enumerate() {
                let clip: Vec4 = view_proj * v.world.extend(1.0);
                if clip.w < cam.near {
                    behind = true;
                    break;
                }
                let ndc = clip.truncate() / clip.w;
                sv[i] = ScreenVertex {
                    x: (ndc.x * 0.5 + 0.5) * wf,
                    y: (0.5 - ndc.y * 0.5) * hf,
                    z: ndc.z,
                    color: v.color,
                };
            }
            if !behind {
                self.raster(&sv);
            }
        }
        self.times.raster_ms = clock.lap();

        self.post(&pp);
        self.times.post_ms = clock.lap();

        self.draw_ui(world);
        self.times.ui_ms = clock.lap();
    }

    fn raster(&mut self, v: &[ScreenVertex; 3]) {
        let area = (v[1].x - v[0].x) * (v[2].y - v[0].y) - (v[2].x - v[0].x) * (v[1].y - v[0].y);
        // Counter-clockwise in world space is clockwise on a screen with y down.
        if area >= -1e-6 {
            return;
        }
        let inv_area = 1.0 / area;
        let min_x = v.iter().map(|p| p.x).fold(f32::INFINITY, f32::min).floor().max(0.0) as usize;
        let max_x = (v.iter().map(|p| p.x).fold(f32::NEG_INFINITY, f32::max).ceil() as usize)
            .min(self.width);
        let min_y = v.iter().map(|p| p.y).fold(f32::INFINITY, f32::min).floor().max(0.0) as usize;
        let max_y = (v.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max).ceil() as usize)
            .min(self.height);
        if min_x >= max_x || min_y >= max_y {
            return;
        }
        let edge = |a: &ScreenVertex, b: &ScreenVertex, x: f32, y: f32| {
            (b.x - a.x) * (y - a.y) - (b.y - a.y) * (x - a.x)
        };
        for y in min_y..max_y {
            let py = y as f32 + 0.5;
            let row = y * self.width;
            let px0 = min_x as f32 + 0.5;
            let mut w0 = edge(&v[1], &v[2], px0, py);
            let mut w1 = edge(&v[2], &v[0], px0, py);
            let mut w2 = edge(&v[0], &v[1], px0, py);
            let (d0, d1, d2) = (-(v[2].y - v[1].y), -(v[0].y - v[2].y), -(v[1].y - v[0].y));
            for x in min_x..max_x {
                if w0 <= 0.0 && w1 <= 0.0 && w2 <= 0.0 {
                    let (b0, b1, b2) = (w0 * inv_area, w1 * inv_area, w2 * inv_area);
                    let z = b0 * v[0].z + b1 * v[1].z + b2 * v[2].z;
                    let i = row + x;
                    if z < self.depth[i] {
                        self.depth[i] = z;
                        self.hdr[i] = v[0].color * b0 + v[1].color * b1 + v[2].color * b2;
                    }
                }
                w0 += d0;
                w1 += d1;
                w2 += d2;
            }
        }
    }

    fn post(&mut self, pp: &PostProcessSettings) {
        let aces_lut = std::mem::take(&mut self.aces_lut);
        self.post_with(pp, aces_lut);
    }

    fn post_with(&mut self, pp: &PostProcessSettings, aces_lut: Vec<f32>) {
        self.aces_lut = aces_lut;
        let (w, h) = (self.width, self.height);
        let (bw, bh) = (w.div_ceil(BLOOM_DIV), h.div_ceil(BLOOM_DIV));
        let bloom_on = self.bloom && pp.bloom_enabled;
        if bloom_on {
            // Prefilter at a quarter of the size: the brightest of a few samples, soft knee.
            for by in 0..bh {
                for bx in 0..bw {
                    let (x, y) = ((bx * BLOOM_DIV + 1).min(w - 1), (by * BLOOM_DIV + 1).min(h - 1));
                    let c = self.hdr[y * w + x];
                    let bright = c.max_element();
                    let soft = (bright - pp.bloom_threshold + pp.bloom_knee).clamp(0.0, 2.0 * pp.bloom_knee);
                    let soft = soft * soft / (4.0 * pp.bloom_knee + 1e-4);
                    let contrib = soft.max(bright - pp.bloom_threshold) / bright.max(1e-4);
                    self.bloom_a[by * bw + bx] = c * contrib.max(0.0);
                }
            }
            // Two box blurs, one in each direction, with a radius of 4 texels.
            const R: usize = 4;
            let norm = 1.0 / (2 * R + 1) as f32;
            for by in 0..bh {
                for bx in 0..bw {
                    let mut sum = Vec3::ZERO;
                    for k in bx.saturating_sub(R)..(bx + R + 1).min(bw) {
                        sum += self.bloom_a[by * bw + k];
                    }
                    self.bloom_b[by * bw + bx] = sum * norm;
                }
            }
            for by in 0..bh {
                for bx in 0..bw {
                    let mut sum = Vec3::ZERO;
                    for k in by.saturating_sub(R)..(by + R + 1).min(bh) {
                        sum += self.bloom_b[k * bw + bx];
                    }
                    self.bloom_a[by * bw + bx] = sum * norm;
                }
            }
        }
        let lut = &self.srgb_lut;
        let to_byte = |c: f32| lut[(c.clamp(0.0, 1.0) * 4095.0) as usize] as u32;
        let vig_x: Vec<f32> = (0..w)
            .map(|x| {
                let cx = (x as f32 + 0.5) / w as f32 * 2.0 - 1.0;
                cx * cx
            })
            .collect();
        let (exposure, sat, contrast, bloom_k) =
            (pp.exposure, pp.saturation, pp.contrast, pp.bloom_intensity);
        // ACES works on each channel alone, so a table over [0, 8) replaces the division.
        const ACES_N: usize = 2048;
        const ACES_MAX: f32 = 8.0;
        if self.aces_lut.len() != ACES_N {
            self.aces_lut = (0..ACES_N)
                .map(|i| {
                    let x = i as f32 / ACES_N as f32 * ACES_MAX;
                    ((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14)).clamp(0.0, 1.0)
                })
                .collect();
        }
        let aces_lut = &self.aces_lut;
        let aces = |x: f32| aces_lut[((x * (ACES_N as f32 / ACES_MAX)) as usize).min(ACES_N - 1)];
        for y in 0..h {
            let cy = (y as f32 + 0.5) / h as f32 * 2.0 - 1.0;
            let cy2 = cy * cy;
            let row = &self.hdr[y * w..(y + 1) * w];
            let out = &mut self.pixels[y * w..(y + 1) * w];
            let brow = &self.bloom_a[(y / BLOOM_DIV) * bw..(y / BLOOM_DIV + 1) * bw];
            for x in 0..w {
                let mut c = row[x];
                if bloom_on {
                    c += brow[x / BLOOM_DIV] * bloom_k;
                }
                let (r, g, b) = (aces(c.x * exposure), aces(c.y * exposure), aces(c.z * exposure));
                let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
                let v = (1.0 - (vig_x[x] + cy2) * 0.14).clamp(0.72, 1.0);
                let grade = |ch: f32| ((luma + (ch - luma) * sat - 0.5) * contrast + 0.5) * v;
                out[x] = (to_byte(grade(r)) << 16) | (to_byte(grade(g)) << 8) | to_byte(grade(b));
            }
        }
    }

    fn blend(&mut self, x: usize, y: usize, rgb: [u8; 3], alpha: f32) {
        if x >= self.width || y >= self.height || alpha <= 0.0 {
            return;
        }
        let p = &mut self.pixels[y * self.width + x];
        let a = alpha.min(1.0);
        let mix = |dst: u32, src: u8| ((dst as f32) * (1.0 - a) + src as f32 * a) as u32;
        let (r, g, b) = ((*p >> 16) & 255, (*p >> 8) & 255, *p & 255);
        *p = (mix(r, rgb[0]) << 16) | (mix(g, rgb[1]) << 8) | mix(b, rgb[2]);
    }

    fn draw_ui(&mut self, world: &mut World) {
        let Some(draw_list) = world.get_resource::<UiDrawList>().cloned() else {
            return;
        };
        let mut fonts = world.remove_resource::<UiFonts>();
        for layer in &draw_list.layers {
            for shape in &layer.shapes {
                let c = shape.color;
                let rgb = [
                    (c.r.clamp(0.0, 1.0) * 255.0) as u8,
                    (c.g.clamp(0.0, 1.0) * 255.0) as u8,
                    (c.b.clamp(0.0, 1.0) * 255.0) as u8,
                ];
                let r = shape.rect;
                let (x0, y0) = (r.x.max(0.0) as usize, r.y.max(0.0) as usize);
                let (x1, y1) = (
                    ((r.x + r.width).max(0.0) as usize).min(self.width),
                    ((r.y + r.height).max(0.0) as usize).min(self.height),
                );
                for y in y0..y1 {
                    for x in x0..x1 {
                        let inside = match shape.kind {
                            ShapeKind::Outline { width } => {
                                let (fx, fy) = (x as f32 - r.x, y as f32 - r.y);
                                fx < width || fy < width || fx > r.width - width || fy > r.height - width
                            }
                            ShapeKind::Circle => {
                                let (dx, dy) = (
                                    (x as f32 + 0.5 - r.x) / r.width * 2.0 - 1.0,
                                    (y as f32 + 0.5 - r.y) / r.height * 2.0 - 1.0,
                                );
                                dx * dx + dy * dy <= 1.0
                            }
                            _ => true,
                        };
                        if inside {
                            self.blend(x, y, rgb, c.a);
                        }
                    }
                }
            }
            if let (Some(fonts), Some(layout)) = (fonts.as_mut(), world.get_resource::<UiLayout>()) {
                for text in &layer.texts {
                    let Some(buffer) = layout.text(text.element) else {
                        continue;
                    };
                    let c = text.color;
                    let color = cosmic_text::Color::rgba(
                        (c.r * 255.0) as u8,
                        (c.g * 255.0) as u8,
                        (c.b * 255.0) as u8,
                        (c.a * 255.0) as u8,
                    );
                    let (ox, oy) = (text.rect.x, text.rect.y);
                    let mut spans: Vec<(i32, i32, u32, u32, cosmic_text::Color)> = Vec::new();
                    buffer.draw(fonts.system_mut(), &mut self.swash, color, |x, y, w, h, col| {
                        spans.push((x, y, w, h, col));
                    });
                    for (x, y, w, h, col) in spans {
                        let (bx, by) = (ox as i32 + x, oy as i32 + y);
                        for yy in 0..h as i32 {
                            for xx in 0..w as i32 {
                                let (px, py) = (bx + xx, by + yy);
                                if px >= 0 && py >= 0 {
                                    self.blend(
                                        px as usize,
                                        py as usize,
                                        [col.r(), col.g(), col.b()],
                                        col.a() as f32 / 255.0,
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
        if let Some(fonts) = fonts {
            world.insert_resource(fonts);
        }
    }

    /// RGBA bytes for a 2D canvas.
    pub fn rgba(&self, out: &mut Vec<u8>) {
        out.clear();
        out.reserve(self.pixels.len() * 4);
        for p in &self.pixels {
            out.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8, 255]);
        }
    }
}

struct Clock(std::cell::Cell<web_time::Instant>);

impl Clock {
    fn start() -> Self {
        Self(std::cell::Cell::new(web_time::Instant::now()))
    }

    /// The time since the last lap, in milliseconds.
    fn lap(&self) -> f64 {
        let now = web_time::Instant::now();
        let ms = (now - self.0.replace(now)).as_secs_f64() * 1000.0;
        ms
    }
}
