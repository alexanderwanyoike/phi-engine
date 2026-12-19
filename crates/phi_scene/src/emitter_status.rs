/// The state of one emitter in `ParticlesState`.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct EmitterStatus {
    pub name: String,
    pub emitting: bool,
    /// The live particles.
    pub count: u32,
}
