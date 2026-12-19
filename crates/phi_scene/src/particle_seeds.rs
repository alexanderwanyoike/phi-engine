/// Gives the seeds of the effects that have no seed, in the order of the calls, so a run
/// repeats and two entities with one effect do not look the same.
#[derive(Debug, Default)]
pub struct ParticleSeeds {
    next: u32,
}

impl ParticleSeeds {
    pub fn take(&mut self) -> u32 {
        let seed = self.next;
        self.next = self.next.wrapping_add(1);
        seed
    }
}
