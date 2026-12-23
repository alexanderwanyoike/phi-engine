use phi_core::{Color, Vec2, Vec3};

/// One line segment in the 2D world with a linear RGBA colour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DebugLine2D {
    pub start: Vec2,
    pub end: Vec2,
    pub color: Color,
}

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
    pub lines_2d: Vec<DebugLine2D>,
    pub lines_3d: Vec<DebugLine3D>,
}

impl DebugLines {
    pub(crate) fn join(mut self, other: Self) -> Self {
        self.lines_2d.extend(other.lines_2d);
        self.lines_3d.extend(other.lines_3d);
        self
    }
}
