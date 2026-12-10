use std::f32::consts::FRAC_1_SQRT_2;
use std::sync::OnceLock;

use phi_core::{Vec2, Vec3};
use phi_render::{FrameDesc, SpriteDesc, SPRITE_HOT_CORE_EMISSIVE_BOOST, SPRITE_HOT_CORE_SCALE};
use phi_scene::Shape2D;
use tiny_skia::{FillRule, Mask, Path, PathBuilder, Rect};

use crate::{
    cpu_images::CpuImages,
    hdr_image::HdrImage,
    image_sprite,
    paths::{polygon, rounded_rect},
    sprite_placement::SpritePlacement,
    CpuRenderError,
};

#[derive(Default)]
pub(crate) struct Scene2d {
    mask: Option<Mask>,
}

impl Scene2d {
    pub(crate) fn draw(
        &mut self,
        scene: &mut HdrImage,
        frame: &FrameDesc,
        images: &mut CpuImages,
    ) -> Result<(), CpuRenderError> {
        scene
            .pixels
            .fill(Vec3::from(frame.camera_2d.clear_color.to_rgb_array()));
        self.draw_sprites(scene, frame, images)
    }

    pub(crate) fn draw_sprites(
        &mut self,
        scene: &mut HdrImage,
        frame: &FrameDesc,
        images: &mut CpuImages,
    ) -> Result<(), CpuRenderError> {
        let camera = frame.camera_2d;
        let units_per_pixel = 2.0 * camera.half_height.max(0.001) / scene.height as f32;
        let pixels_per_unit = units_per_pixel.recip();
        let half_scene = Vec2::new(scene.width as f32, scene.height as f32) * 0.5;
        let flip_y = Vec2::new(pixels_per_unit, -pixels_per_unit);

        for sprite in &frame.sprites {
            let centre = half_scene + (sprite.transform.position - camera.position) * flip_y;
            let Some(placement) = SpritePlacement::new(scene, sprite, centre, pixels_per_unit)
            else {
                continue;
            };
            if sprite.image.is_some() {
                if let Some(region) = images.region(&frame.assets.images, sprite)? {
                    image_sprite::draw(scene, sprite, &placement, region)?;
                }
            } else {
                self.draw_sprite(scene, sprite, &placement)?;
            }
        }
        Ok(())
    }

    fn draw_sprite(
        &mut self,
        scene: &mut HdrImage,
        sprite: &SpriteDesc,
        placement: &SpritePlacement,
    ) -> Result<(), CpuRenderError> {
        let sprite_alpha = sprite.color.a.clamp(0.0, 1.0);
        if sprite_alpha < 0.002 {
            return Ok(());
        }
        let SpritePlacement {
            left,
            top,
            width,
            height,
            transform,
        } = *placement;
        let Some(inverse) = transform.invert() else {
            return Ok(());
        };
        let Some(path) = cached_shape_path(sprite.shape) else {
            return Ok(());
        };

        let needs_mask = self
            .mask
            .as_ref()
            .is_none_or(|m| m.width() != scene.width || m.height() != scene.height);
        if needs_mask {
            let mask = Mask::new(scene.width, scene.height).ok_or(CpuRenderError::TargetSize {
                width: scene.width,
                height: scene.height,
            })?;
            self.mask = Some(mask);
        }
        let mask = self.mask.as_mut().expect("allocated sprite mask");
        mask.fill_path(path, FillRule::EvenOdd, true, transform);

        let emissive = sprite.emissive;
        let base = Vec3::from(sprite.color.to_rgb_array()) * emissive;
        let hot = base * SPRITE_HOT_CORE_SCALE
            + Vec3::splat(SPRITE_HOT_CORE_EMISSIVE_BOOST * (emissive - 1.0).max(0.0));
        let halo_strength = 0.28 * (emissive - 0.8).clamp(0.0, 2.0);
        let has_halo = halo_strength > 0.0;

        let step_x = Vec2::new(inverse.sx, inverse.ky);
        let step_y = Vec2::new(inverse.kx, inverse.sy);
        let origin = Vec2::new(
            inverse.sx * 0.5 + inverse.kx * 0.5 + inverse.tx,
            inverse.ky * 0.5 + inverse.sy * 0.5 + inverse.ty,
        );

        let mask_stride = mask.width() as usize;
        let mask_height = mask.height() as usize;
        let mask_data = mask.data();
        let w = width as usize;
        let h = height as usize;
        let scene_w = scene.width as usize;
        let left_u = left as usize;
        let top_u = top as usize;
        let shape = sprite.shape;

        for y in 0..h {
            let mut p = origin + step_y * y as f32;
            let mask_row = &mask_data[y * mask_stride..y * mask_stride + w];
            let scene_row_start = (top_u + y) * scene_w + left_u;
            let scene_row = &mut scene.pixels[scene_row_start..scene_row_start + w];
            for x in 0..w {
                let mask_byte = mask_row[x];
                if !has_halo && mask_byte == 0 {
                    p += step_x;
                    continue;
                }
                let quad_edge = p.abs().max_element();
                if quad_edge <= 1.0 {
                    let d = distance(shape, p);
                    let inside = mask_byte as f32 * (1.0 / 255.0);
                    // Mask coverage comes from tiny-skia; the local, shader-defined halo and hot core
                    // preserve the luminous sprite appearance before the shared bloom curve.
                    let halo = if has_halo {
                        let falloff = if d > 0.0 { (-d * 7.5).exp() } else { 1.0 };
                        let edge_fade = if quad_edge > 0.70 {
                            1.0 - smoothstep(0.70, 0.98, quad_edge)
                        } else {
                            1.0
                        };
                        falloff * edge_fade * halo_strength
                    } else {
                        0.0
                    };
                    let alpha = (inside + halo).clamp(0.0, 1.0) * sprite_alpha;
                    if alpha >= 0.002 {
                        let rgb = if d < 0.0 {
                            base.lerp(hot, smoothstep(0.0, -0.38, d) * 0.45)
                        } else {
                            base
                        };
                        scene_row[x] = scene_row[x].lerp(rgb, alpha);
                    }
                }
                p += step_x;
            }
        }

        let clear_w = (w + 1).min(mask_stride);
        let clear_h = (h + 1).min(mask_height);
        let mask_data_mut = mask.data_mut();
        for y in 0..clear_h {
            mask_data_mut[y * mask_stride..y * mask_stride + clear_w].fill(0);
        }
        Ok(())
    }
}

fn cached_shape_path(shape: Shape2D) -> Option<&'static Path> {
    static PATHS: OnceLock<[Option<Path>; 5]> = OnceLock::new();
    let paths = PATHS.get_or_init(|| {
        [
            build_shape_path(Shape2D::Quad),
            build_shape_path(Shape2D::Circle),
            build_shape_path(Shape2D::Ring),
            build_shape_path(Shape2D::Diamond),
            build_shape_path(Shape2D::Triangle),
        ]
    });
    let index = match shape {
        Shape2D::Quad => 0,
        Shape2D::Circle => 1,
        Shape2D::Ring => 2,
        Shape2D::Diamond => 3,
        Shape2D::Triangle => 4,
    };
    paths[index].as_ref()
}

fn build_shape_path(shape: Shape2D) -> Option<Path> {
    match shape {
        Shape2D::Quad => {
            let mut path = PathBuilder::new();
            rounded_rect(&mut path, Rect::from_ltrb(-0.82, -0.82, 0.82, 0.82)?, 0.16);
            path.finish()
        }
        Shape2D::Circle => PathBuilder::from_circle(0.0, 0.0, 0.82),
        Shape2D::Ring => {
            let mut path = PathBuilder::new();
            path.push_circle(0.0, 0.0, 0.79);
            path.push_circle(0.0, 0.0, 0.57);
            path.finish()
        }
        Shape2D::Diamond => {
            let r = 0.58 / FRAC_1_SQRT_2;
            polygon(&[(r, 0.0), (0.0, r), (-r, 0.0), (0.0, -r)])
        }
        Shape2D::Triangle => {
            let side = 0.72 / 1.05;
            let h = side / 3.0_f32.sqrt();
            polygon(&[(-2.0 * h, 0.0), (h, side), (h, -side)])
        }
    }
}

// The sprite shader's SDF is used only for its emissive halo and core.
#[inline(always)]
fn distance(shape: Shape2D, p: Vec2) -> f32 {
    match shape {
        Shape2D::Quad => {
            let q = p.abs() - Vec2::splat(0.82 - 0.16);
            q.max(Vec2::ZERO).length() + q.max_element().min(0.0) - 0.16
        }
        Shape2D::Circle => p.length() - 0.82,
        Shape2D::Ring => (p.length() - 0.68).abs() - 0.11,
        Shape2D::Diamond => (p.x.abs() + p.y.abs()) * FRAC_1_SQRT_2 - 0.58,
        Shape2D::Triangle => {
            let k = 3.0_f32.sqrt();
            let p = p * 1.05;
            let mut q = Vec2::new(p.y.abs() - 0.72, -p.x + 0.72 / k);
            if q.x + k * q.y > 0.0 {
                q = Vec2::new(q.x - k * q.y, -k * q.x - q.y) * 0.5;
            }
            q.x -= q.x.clamp(-1.44, 0.0);
            -q.length() * q.y.signum()
        }
    }
}

#[inline(always)]
fn smoothstep(a: f32, b: f32, value: f32) -> f32 {
    let t = ((value - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
