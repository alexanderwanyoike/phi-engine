use phi_core::Vec3;

/// The forces on the particles of one emitter, in the space of their positions.
///
/// The update order (the force changes the velocity, then the velocity moves the position)
/// copies Godot 4.5 `scene/3d/cpu_particles_3d.cpp` (MIT, Copyright (c) 2014-present Godot
/// Engine contributors). `docs/ARCHITECTURE.md` (Particles) gives the changes from Godot.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ParticleForces {
    pub(crate) gravity: Vec3,
    pub(crate) origin: Vec3,
    /// Length 1.
    pub(crate) axis: Vec3,
    pub(crate) radial: f32,
    pub(crate) tangential: f32,
    pub(crate) drag: f32,
}

impl ParticleForces {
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
