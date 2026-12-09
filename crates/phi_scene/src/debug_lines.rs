use phi_core::{Color, Vec3};

/// One line segment in world space with a linear RGBA colour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DebugLine3D {
    pub start: Vec3,
    pub end: Vec3,
    pub color: Color,
}

/// Debug geometry for the frame extractor.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct DebugLines {
    pub lines_3d: Vec<DebugLine3D>,
}
