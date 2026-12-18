use thiserror::Error;

/// A particles command that the entity or its effect cannot take.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ParticlesError {
    #[error("The entity {0} has no Particles. Give an effect with particles.set.")]
    NoParticles(u64),
}
