use phi_core::Vec3;
use phi_scene::EmitterDesc;

/// The forces on the particles of one emitter, in the space of their positions.
///
/// Godot turns tangential acceleration around gravity and takes a fixed speed away for damping.
/// Here it turns around `axis`, so sparks spiral with no gravity, and `drag` is exponential, so
/// the step rate does not change the result.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ParticleForces {
    gravity: Vec3,
    origin: Vec3,
    /// Length 1.
    axis: Vec3,
    radial: f32,
    tangential: f32,
    drag: f32,
}

impl ParticleForces {
    pub(crate) fn new(desc: &EmitterDesc, origin: Vec3, axis: Vec3) -> Self {
        Self {
            gravity: desc.gravity,
            origin,
            axis,
            radial: desc.radial_acceleration,
            tangential: desc.tangential_acceleration,
            drag: desc.drag,
        }
    }

    pub(crate) fn step(&self, position: &mut Vec3, velocity: &mut Vec3, dt: f32) {
        let diff = *position - self.origin;
        let force = self.gravity
            + self.radial * diff.normalize_or_zero()
            + self.tangential * self.axis.cross(diff).normalize_or_zero();
        *velocity += force * dt;
        *velocity *= libm::expf(-self.drag * dt);
        *position += *velocity * dt;
    }
}
