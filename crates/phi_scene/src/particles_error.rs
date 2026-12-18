use thiserror::Error;

use crate::particle_effect::nearest_name;

/// A particles command that the entity or its effect cannot take.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ParticlesError {
    #[error("The entity {0} has no Particles. Give an effect with particles.set.")]
    NoParticles(u64),
    /// A patch that makes a bad emitter, with the path and the message of an effect file.
    #[error("{0}")]
    BadPatch(String),
    #[error(
        "Particles of {effect} has no emitter '{emitter}'. {}",
        hint(emitter, known)
    )]
    UnknownEmitter {
        effect: String,
        emitter: String,
        /// The emitter names of the effect, in file order.
        known: Vec<String>,
    },
}

fn hint(emitter: &str, known: &[String]) -> String {
    let known: Vec<&str> = known.iter().map(String::as_str).collect();
    match nearest_name(emitter, &known) {
        Some(name) => format!("Did you mean '{name}'?"),
        None => format!("It has {}.", known.join(", ")),
    }
}
