use phi_core::Transform3D;

/// A sampled animation pose for rendering only.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderPose3D(pub Transform3D);
