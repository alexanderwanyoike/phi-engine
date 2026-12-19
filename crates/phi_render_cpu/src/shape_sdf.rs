use std::f32::consts::FRAC_1_SQRT_2;

use phi_core::Vec2;
use phi_scene::Shape2D;

/// The signed distance to the edge of the shape, as `shape_distance` in `shape_sdf.wesl`.
pub(crate) fn shape_distance(shape: Shape2D, p: Vec2) -> f32 {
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

pub(crate) fn smoothstep(a: f32, b: f32, value: f32) -> f32 {
    let t = ((value - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
