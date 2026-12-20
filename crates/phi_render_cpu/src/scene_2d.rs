use std::f32::consts::FRAC_1_SQRT_2;

use phi_core::{Vec2, Vec3};
use phi_render::{
    draw_order_2d, FrameDesc, SpriteDesc, SPRITE_HOT_CORE_EMISSIVE_BOOST, SPRITE_HOT_CORE_SCALE,
};
use phi_scene::{CameraClear, Shape2D};
use tiny_skia::{FillRule, Mask, Path, PathBuilder, Point, Rect};

use crate::{
    cpu_images::CpuImages,
    hdr_image::HdrImage,
    image_sprite, particles,
    paths::{polygon, rounded_rect},
    shape_sdf::{shape_distance, smoothstep},
    sky,
    sprite_placement::SpritePlacement,
    CpuRenderError,
};

pub(crate) fn draw(
    scene: &mut HdrImage,
    frame: &FrameDesc,
    images: &mut CpuImages,
) -> Result<(), CpuRenderError> {
    match frame.camera_2d.clear {
        CameraClear::Sky => sky::draw(scene, frame),
        CameraClear::Color(color) => scene.pixels.fill(Vec3::from(color.to_rgb_array())),
    }
    draw_sprites(scene, frame, images)
}

/// Maps 2D world positions to scene pixels for the 2D camera.
pub(crate) struct View2d {
    centre: Vec2,
    camera: Vec2,
    pub units_per_pixel: f32,
}

impl View2d {
    fn new(scene: &HdrImage, frame: &FrameDesc) -> Self {
        let camera = frame.camera_2d;
        Self {
            centre: Vec2::new(scene.width as f32, scene.height as f32) * 0.5,
            camera: camera.position,
            units_per_pixel: 2.0 * camera.half_height.max(0.001) / scene.height as f32,
        }
    }

    pub fn screen(&self, position: Vec2) -> Vec2 {
        self.centre + (position - self.camera) * Vec2::new(1.0, -1.0) / self.units_per_pixel
    }
}

/// Draws the sprites and the 2D particle draws in one order, by `z`, then by entity. A
/// particle draw with the key of a sprite draws after it, as on Full and Standard.
pub(crate) fn draw_sprites(
    scene: &mut HdrImage,
    frame: &FrameDesc,
    images: &mut CpuImages,
) -> Result<(), CpuRenderError> {
    let camera = frame.camera_2d;
    let view = View2d::new(scene, frame);
    let particles = frame.particles.draws_2d(camera.layer_mask);
    let mut next = 0;
    for sprite in frame
        .sprites
        .iter()
        .filter(|sprite| camera.layer_mask.includes(sprite.layer_bit))
    {
        if let Some(entity) = sprite.entity {
            while let Some(&(draw, z)) = particles.get(next) {
                if draw_order_2d((z, draw.entity), (sprite.transform.z, entity)).is_ge() {
                    break;
                }
                particles::draw_2d(scene, frame, &view, images, draw)?;
                next += 1;
            }
        }
        let centre = view.screen(sprite.transform.position);
        let Some(placement) =
            SpritePlacement::new(scene, sprite, centre, view.units_per_pixel.recip())
        else {
            continue;
        };
        if sprite
            .image
            .is_some_and(|link| link.image_handle().is_some())
        {
            if let Some(region) = images.region(&frame.assets.images, sprite)? {
                image_sprite::draw(scene, sprite, &placement, region)?;
            }
        } else {
            draw_sprite(scene, sprite, &placement)?;
        }
    }
    for &(draw, _) in &particles[next..] {
        particles::draw_2d(scene, frame, &view, images, draw)?;
    }
    Ok(())
}

fn draw_sprite(
    scene: &mut HdrImage,
    sprite: &SpriteDesc,
    placement: &SpritePlacement,
) -> Result<(), CpuRenderError> {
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
    let Some(path) = shape_path(sprite.shape) else {
        return Ok(());
    };
    let mut mask = Mask::new(width, height).ok_or(CpuRenderError::TargetSize { width, height })?;
    mask.fill_path(&path, FillRule::EvenOdd, true, transform);
    let emissive = sprite.emissive;
    let base = Vec3::from(sprite.color.to_rgb_array()) * emissive;
    let hot = base * SPRITE_HOT_CORE_SCALE
        + Vec3::splat(SPRITE_HOT_CORE_EMISSIVE_BOOST * (emissive - 1.0).max(0.0));
    for y in 0..height {
        for x in 0..width {
            let mut point = Point::from_xy(x as f32 + 0.5, y as f32 + 0.5);
            inverse.map_point(&mut point);
            let p = Vec2::new(point.x, point.y);
            let quad_edge = p.abs().max_element();
            if quad_edge > 1.0 {
                continue;
            }
            // The sprite shader's SDF is used only for its emissive halo and core.
            let d = shape_distance(sprite.shape, p);
            let inside = mask.data()[(y * width + x) as usize] as f32 / 255.0;
            // Mask coverage comes from tiny-skia; the local, shader-defined halo and hot core
            // preserve the luminous sprite appearance before the shared bloom curve.
            let halo = (-d.max(0.0) * 7.5).exp()
                * 0.28
                * (1.0 - smoothstep(0.70, 0.98, quad_edge))
                * (emissive - 0.8).clamp(0.0, 2.0);
            let alpha = (inside + halo).clamp(0.0, 1.0) * sprite.color.a.clamp(0.0, 1.0);
            if alpha < 0.002 {
                continue;
            }
            let rgb = base.lerp(hot, smoothstep(0.0, -0.38, d) * 0.45);
            let (px, py) = (left + x, top + y);
            scene.set(px, py, scene.at(px, py).lerp(rgb, alpha));
        }
    }
    Ok(())
}

fn shape_path(shape: Shape2D) -> Option<Path> {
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
