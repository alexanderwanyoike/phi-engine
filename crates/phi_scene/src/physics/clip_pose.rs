use phi_core::Transform3D;

/// The pose that the clips give a bone whose part physics moves. `phi_animation` writes the clip
/// pose of such a bone here, and leaves its `Transform3D` and `RenderPose3D` to physics.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClipPose(pub Transform3D);
