use phi_core::Vec3;

/// The values of one particle at its birth, for `ParticleStore::push`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct NewParticle {
    pub(crate) age: f32,
    pub(crate) lifetime: f32,
    pub(crate) seed: u32,
    pub(crate) position: Vec3,
    pub(crate) velocity: Vec3,
    pub(crate) size: f32,
    pub(crate) rotation: f32,
    pub(crate) spin: f32,
    pub(crate) first_frame: f32,
}
