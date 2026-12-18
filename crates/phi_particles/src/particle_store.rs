/// The live particles of one emitter, one `Vec` for each field as in bevy_enoki, in spawn order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParticleStore {
    age: Vec<f32>,
    lifetime: Vec<f32>,
    seed: Vec<u32>,
}

impl ParticleStore {
    pub fn len(&self) -> usize {
        self.age.len()
    }

    pub fn is_empty(&self) -> bool {
        self.age.is_empty()
    }

    pub fn ages(&self) -> &[f32] {
        &self.age
    }

    pub fn lifetimes(&self) -> &[f32] {
        &self.lifetime
    }

    /// The seed that gave the random values of each particle.
    pub fn seeds(&self) -> &[u32] {
        &self.seed
    }

    pub(crate) fn clear(&mut self) {
        self.age.clear();
        self.lifetime.clear();
        self.seed.clear();
    }

    pub(crate) fn push(&mut self, age: f32, lifetime: f32, seed: u32) {
        self.age.push(age);
        self.lifetime.push(lifetime);
        self.seed.push(seed);
    }

    /// Ages each particle and removes the particles at the end of their life.
    pub(crate) fn add_age(&mut self, dt: f32) {
        for age in &mut self.age {
            *age += dt;
        }
        // bevy_enoki removes with swap_remove. A stable removal keeps the spawn order, which
        // ribbons and the 2D draw order need.
        let mut kept = 0;
        for index in 0..self.age.len() {
            if self.age[index] < self.lifetime[index] {
                self.age.swap(kept, index);
                self.lifetime.swap(kept, index);
                self.seed.swap(kept, index);
                kept += 1;
            }
        }
        self.age.truncate(kept);
        self.lifetime.truncate(kept);
        self.seed.truncate(kept);
    }
}
