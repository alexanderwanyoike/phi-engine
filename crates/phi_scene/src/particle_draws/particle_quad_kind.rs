use phi_core::Vec3;

/// How the quad of each particle of a draw lies.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum ParticleQuadKind {
    /// Faces the camera and turns with the rotation of the particle.
    #[default]
    Billboard,
    /// Faces the camera, with its y axis along the stretch axis of the instance.
    Velocity,
    /// Lies in the plane of the X and Y axes of the emitter, as unit world vectors, and turns
    /// in it with the rotation of the particle.
    Flat { x: Vec3, y: Vec3 },
    /// One strip through the instances in their order. Each instance is a point with a width,
    /// a tangent and a texture `u`.
    Ribbon,
}
