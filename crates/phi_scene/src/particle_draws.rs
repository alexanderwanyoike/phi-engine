//! The particles to draw in this frame. `phi_particles` writes them after each step, and the
//! renderers only sort and draw them.

mod particle_draw;
mod particle_instance;
mod particle_look;
mod particle_place;

pub use particle_draw::ParticleDraw;
pub use particle_instance::ParticleInstance;
pub use particle_look::ParticleLook;
pub use particle_place::ParticlePlace;

/// One draw for each emitter with live particles, in entity and emitter order, and the
/// instances of all draws.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParticleDraws {
    pub draws: Vec<ParticleDraw>,
    pub instances: Vec<ParticleInstance>,
}
