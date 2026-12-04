use glam::{Vec2, Vec3};

use crate::{
    clip::{clip_triangle, ClipVertex},
    hdr_image::HdrImage,
    lighting::Lighting,
};

#[derive(Clone, Copy)]
struct ScreenVertex {
    screen: Vec2,
    depth: f32,
    inverse_w: f32,
    position_over_w: Vec3,
    normal_over_w: Vec3,
}

impl ScreenVertex {
    fn project(vertex: ClipVertex, size: Vec2) -> Option<Self> {
        if !vertex.clip.is_finite() || vertex.clip.w <= 0.0 {
            return None;
        }
        let inverse_w = vertex.clip.w.recip();
        let ndc = vertex.clip.truncate() * inverse_w;
        let screen = (Vec2::new(ndc.x, -ndc.y) * 0.5 + Vec2::splat(0.5)) * size;
        Some(Self {
            screen,
            depth: ndc.z,
            inverse_w,
            position_over_w: vertex.position * inverse_w,
            normal_over_w: vertex.normal * inverse_w,
        })
    }
}

pub(crate) fn draw_triangle(
    scene: &mut HdrImage,
    depth: &mut [f32],
    triangle: [ClipVertex; 3],
    lighting: &Lighting<'_>,
) {
    if triangle.iter().any(|v| !v.clip.is_finite()) {
        return;
    }
    if triangle.iter().copied().all(ClipVertex::inside) {
        draw_clipped_triangle(scene, depth, triangle, lighting);
    } else {
        let polygon = clip_triangle(triangle);
        for i in 2..polygon.len() {
            draw_clipped_triangle(
                scene,
                depth,
                [polygon[0], polygon[i - 1], polygon[i]],
                lighting,
            );
        }
    }
}

fn edge(a: Vec2, b: Vec2, p: Vec2) -> f32 {
    (b - a).perp_dot(p - a)
}

fn draw_clipped_triangle(
    scene: &mut HdrImage,
    depth: &mut [f32],
    triangle: [ClipVertex; 3],
    lighting: &Lighting<'_>,
) {
    let size = Vec2::new(scene.width as f32, scene.height as f32);
    let [Some(a), Some(b), Some(c)] = triangle.map(|v| ScreenVertex::project(v, size)) else {
        return;
    };
    let area = edge(a.screen, b.screen, c.screen);
    if area.abs() < f32::EPSILON {
        return;
    }
    let min = a.screen.min(b.screen).min(c.screen).floor().max(Vec2::ZERO);
    let max = a.screen.max(b.screen).max(c.screen).ceil().min(size);
    let inverse_area = area.recip();

    // Both windings are visible; the GPU pipeline has no back-face culling.
    for y in min.y as u32..max.y as u32 {
        for x in min.x as u32..max.x as u32 {
            let point = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let wa = edge(b.screen, c.screen, point) * inverse_area;
            let wb = edge(c.screen, a.screen, point) * inverse_area;
            let wc = edge(a.screen, b.screen, point) * inverse_area;
            if wa < 0.0 || wb < 0.0 || wc < 0.0 {
                continue;
            }
            let z = a.depth * wa + b.depth * wb + c.depth * wc;
            let index = y as usize * scene.width as usize + x as usize;
            if !(0.0..=1.0).contains(&z) || z >= depth[index] {
                continue;
            }
            // Interpolate world position and normal instead of light at the vertices.
            // Large ground triangles then receive small point lights without subdivision.
            let inverse_w = a.inverse_w * wa + b.inverse_w * wb + c.inverse_w * wc;
            if inverse_w <= 0.0 {
                continue;
            }
            let position =
                (a.position_over_w * wa + b.position_over_w * wb + c.position_over_w * wc)
                    / inverse_w;
            let normal =
                (a.normal_over_w * wa + b.normal_over_w * wb + c.normal_over_w * wc) / inverse_w;
            depth[index] = z;
            scene.pixels[index] = lighting.shade(position, normal);
        }
    }
}
