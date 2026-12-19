use serde::Serialize;

use crate::EmitterStatus;

/// The state of the `Particles` of an entity after the last step. `phi_particles` writes it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ParticlesState {
    pub playing: bool,
    /// No emitter can spawn again and no particle lives.
    pub finished: bool,
    /// In the order of the effect file.
    pub emitters: Vec<EmitterStatus>,
    /// The first patch of the entity that the effect could not take.
    pub error: Option<String>,
}
