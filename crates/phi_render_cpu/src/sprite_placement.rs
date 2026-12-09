use phi_core::Vec2;
use phi_render::SpriteDesc;
use tiny_skia::Transform;

use crate::hdr_image::HdrImage;

pub(crate) struct SpritePlacement {
    pub left: u32,
    pub top: u32,
    pub width: u32,
    pub height: u32,
    pub transform: Transform,
}

impl SpritePlacement {
    pub fn new(
        scene: &HdrImage,
        sprite: &SpriteDesc,
        centre: Vec2,
        pixels_per_unit: f32,
    ) -> Option<Self> {
        let scale = sprite.transform.scale * pixels_per_unit;
        if !centre.is_finite() || !scale.is_finite() || scale.x == 0.0 || scale.y == 0.0 {
            return None;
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
            return None;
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
        Some(Self {
            left,
            top,
            width,
            height,
            transform,
        })
    }
}
