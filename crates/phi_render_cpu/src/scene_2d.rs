use std::f32::consts::FRAC_1_SQRT_2;

use phi_core::{Vec2, Vec3};
use phi_render::{FrameDesc, SpriteDesc};
use phi_scene::Shape2D;
use tiny_skia::{FillRule, Mask, Path, PathBuilder, Point, Rect, Transform};

use crate::{
    hdr_image::HdrImage,
    paths::{polygon, rounded_rect},
    CpuRenderError,
};

pub(crate) fn draw(scene: &mut HdrImage, frame: &FrameDesc) -> Result<(), CpuRenderError> {
    let camera = frame.camera_2d;
    let units_per_pixel = 2.0 * camera.half_height.max(0.001) / scene.height as f32;
    let half_size = Vec2::new(scene.width as f32, scene.height as f32) * units_per_pixel * 0.5;
    let clear = Vec3::from(camera.clear_color.to_rgb_array());
    if camera.show_grid && frame.meshes.is_empty() {
        for y in 0..scene.height {
            for x in 0..scene.width {
                let (u, v) = scene.uv(x, y);
                let ndc = Vec2::new(u * 2.0 - 1.0, 1.0 - v * 2.0);
                let world = camera.position + ndc * half_size;
                scene.set(x, y, grid(world, ndc, units_per_pixel, frame.time));
            }
        }
    } else {
        scene.pixels.fill(clear);
    }
    draw_sprites(scene, frame)
}

pub(crate) fn draw_sprites(scene: &mut HdrImage, frame: &FrameDesc) -> Result<(), CpuRenderError> {
    let camera = frame.camera_2d;
    let units_per_pixel = 2.0 * camera.half_height.max(0.001) / scene.height as f32;
    for sprite in &frame.sprites {
        let centre = Vec2::new(scene.width as f32, scene.height as f32) * 0.5
            + (sprite.transform.position - camera.position) * Vec2::new(1.0, -1.0)
                / units_per_pixel;
        draw_sprite(scene, sprite, centre, units_per_pixel.recip())?;
    }
    Ok(())
}

fn grid(world: Vec2, ndc: Vec2, pixel: f32, time: f32) -> Vec3 {
    let distance = (ndc * Vec2::new(1.0, 0.85)).length();
    let mut color = Vec3::new(0.032, 0.038, 0.088).lerp(
        Vec3::new(0.008, 0.010, 0.026),
        (distance * 0.82).clamp(0.0, 1.0),
    );
    let line = |point: Vec2, pixel: f32| {
        let shifted = point - Vec2::splat(0.5);
        let nearest = (shifted - shifted.floor() - Vec2::splat(0.5)).abs() / pixel;
        1.0 - nearest.min_element().min(1.0)
    };
    let minor = line(world, pixel);
    let major = line(world * 0.25, pixel * 0.25);
    let pulse = 0.85 + 0.15 * (time * 1.4 + world.length() * 0.18).sin();
    color += Vec3::new(0.05, 0.14, 0.28) * minor * 0.22;
    color += Vec3::new(0.10, 0.36, 0.62) * major * 0.42 * pulse;
    color + Vec3::new(0.25, 0.85, 1.35) * (-(world.length() - 18.0).abs() * 3.8).exp() * 0.75
}

fn draw_sprite(
    scene: &mut HdrImage,
    sprite: &SpriteDesc,
    centre: Vec2,
    pixels_per_unit: f32,
) -> Result<(), CpuRenderError> {
    let scale = sprite.transform.scale * pixels_per_unit;
    if !centre.is_finite() || !scale.is_finite() || scale.x == 0.0 || scale.y == 0.0 {
        return Ok(());
    }
    let (sin, cos) = sprite.transform.rotation.sin_cos();
    let extent = Vec2::new(
        cos.abs() * scale.x.abs() + sin.abs() * scale.y.abs(),
        sin.abs() * scale.x.abs() + cos.abs() * scale.y.abs(),
    );
    let left = (centre.x - extent.x).floor().clamp(0.0, scene.width as f32) as u32;
    let top = (centre.y - extent.y)
        .floor()
        .clamp(0.0, scene.height as f32) as u32;
    let right = (centre.x + extent.x).ceil().clamp(0.0, scene.width as f32) as u32;
    let bottom = (centre.y + extent.y).ceil().clamp(0.0, scene.height as f32) as u32;
    if left >= right || top >= bottom {
        return Ok(());
    }
    let width = right - left;
    let height = bottom - top;
    let transform = Transform::from_row(
        cos * scale.x,
        -sin * scale.x,
        -sin * scale.y,
        -cos * scale.y,
        centre.x - left as f32,
        centre.y - top as f32,
    );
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
    let hot = base * 1.25 + Vec3::splat(0.35 * (emissive - 1.0).max(0.0));
    for y in 0..height {
        for x in 0..width {
            let mut point = Point::from_xy(x as f32 + 0.5, y as f32 + 0.5);
            inverse.map_point(&mut point);
            let p = Vec2::new(point.x, point.y);
            let quad_edge = p.abs().max_element();
            if quad_edge > 1.0 {
                continue;
            }
            let d = distance(sprite.shape, p);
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

// The sprite shader's SDF is used only for its emissive halo and core.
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

fn smoothstep(a: f32, b: f32, value: f32) -> f32 {
    let t = ((value - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
