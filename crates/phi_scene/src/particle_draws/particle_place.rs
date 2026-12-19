use phi_core::Vec3;

/// Where a draw goes among the other draws of the frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParticlePlace {
    /// The draw order of the 2D entity.
    TwoD { z: f32 },
    /// The world position of the 3D entity.
    ThreeD { centre: Vec3 },
}
