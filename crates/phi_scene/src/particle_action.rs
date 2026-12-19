/// A change to the live particles that `phi_particles` applies in its next step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParticleAction {
    /// Spawns `count` particles of the named emitter at the end of the step.
    Burst { emitter: String, count: u32 },
    /// Removes the live particles of each emitter.
    Clear,
    /// Starts each emitter from the start of its cycle, with its prewarm.
    Restart,
}
