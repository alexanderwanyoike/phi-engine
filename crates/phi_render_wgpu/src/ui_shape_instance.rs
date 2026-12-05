use bytemuck::{Pod, Zeroable};
use phi_ui::{ShapeKind, UiShape};

/// One interface shape in the instance vertex buffer of `shaders/ui_shapes.wesl`.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub(crate) struct UiShapeInstance {
    rect: [f32; 4],
    color: [f32; 4],
    kind: u32,
    corner_radius: f32,
    outline_width: f32,
}

impl UiShapeInstance {
    pub(crate) const ATTRIBUTES: [wgpu::VertexAttribute; 5] = wgpu::vertex_attr_array![
        0 => Float32x4,
        1 => Float32x4,
        2 => Uint32,
        3 => Float32,
        4 => Float32,
    ];
}

impl From<&UiShape> for UiShapeInstance {
    fn from(shape: &UiShape) -> Self {
        // The numbers match the KIND constants in shaders/ui_shapes.wesl.
        let (kind, outline_width) = match shape.kind {
            ShapeKind::Rect => (0, 0.0),
            ShapeKind::Outline { width } => (1, width),
            ShapeKind::Circle => (2, 0.0),
            ShapeKind::Diamond => (3, 0.0),
            ShapeKind::Triangle => (4, 0.0),
            ShapeKind::Check => (5, 0.0),
            ShapeKind::ArrowLeft => (6, 0.0),
            ShapeKind::ArrowRight => (7, 0.0),
        };
        Self {
            rect: [
                shape.rect.x,
                shape.rect.y,
                shape.rect.width,
                shape.rect.height,
            ],
            color: shape.color.to_linear(),
            kind,
            corner_radius: shape.corner_radius,
            outline_width,
        }
    }
}
