use phi_core::Vec3;

/// The live particles of one emitter, one `Vec` for each field as in bevy_enoki, in spawn order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParticleStore {
    age: Vec<f32>,
    lifetime: Vec<f32>,
    seed: Vec<u32>,
    position: Vec<Vec3>,
    velocity: Vec<Vec3>,
    /// The start value of the life value `size`.
    size: Vec<f32>,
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

    /// In the space of the emitter for `local` particles, and in the world for `world` particles.
    pub fn positions(&self) -> &[Vec3] {
        &self.position
    }

    /// In the same space as the positions.
    pub fn velocities(&self) -> &[Vec3] {
        &self.velocity
    }

    /// The start value of the life value `size` of each particle.
    pub fn sizes(&self) -> &[f32] {
        &self.size
    }

    pub(crate) fn clear(&mut self) {
        self.age.clear();
        self.lifetime.clear();
        self.seed.clear();
        self.position.clear();
        self.velocity.clear();
        self.size.clear();
    }

    pub(crate) fn push(
        &mut self,
        age: f32,
        lifetime: f32,
        seed: u32,
        position: Vec3,
        velocity: Vec3,
        size: f32,
    ) {
        self.age.push(age);
        self.lifetime.push(lifetime);
        self.seed.push(seed);
        self.position.push(position);
        self.velocity.push(velocity);
        self.size.push(size);
    }

    /// Gives the position and the velocity of each particle to `step`.
    pub(crate) fn move_each(&mut self, mut step: impl FnMut(&mut Vec3, &mut Vec3)) {
        for (position, velocity) in self.position.iter_mut().zip(&mut self.velocity) {
            step(position, velocity);
        }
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
                self.position.swap(kept, index);
                self.velocity.swap(kept, index);
                self.size.swap(kept, index);
                kept += 1;
            }
        }
        self.age.truncate(kept);
        self.lifetime.truncate(kept);
        self.seed.truncate(kept);
        self.position.truncate(kept);
        self.velocity.truncate(kept);
        self.size.truncate(kept);
    }
}
