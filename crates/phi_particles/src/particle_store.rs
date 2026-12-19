use phi_core::Vec3;

use crate::new_particle::NewParticle;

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
    /// Degrees.
    rotation: Vec<f32>,
    /// The start value of the life value `spin_degrees`.
    spin: Vec<f32>,
    /// The first flipbook frame.
    first_frame: Vec<f32>,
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

    /// The rotation of each particle in degrees.
    pub fn rotations(&self) -> &[f32] {
        &self.rotation
    }

    /// The first flipbook frame of each particle.
    pub fn first_frames(&self) -> &[f32] {
        &self.first_frame
    }

    pub(crate) fn clear(&mut self) {
        self.age.clear();
        self.lifetime.clear();
        self.seed.clear();
        self.position.clear();
        self.velocity.clear();
        self.size.clear();
        self.rotation.clear();
        self.spin.clear();
        self.first_frame.clear();
    }

    pub(crate) fn push(&mut self, particle: NewParticle) {
        self.age.push(particle.age);
        self.lifetime.push(particle.lifetime);
        self.seed.push(particle.seed);
        self.position.push(particle.position);
        self.velocity.push(particle.velocity);
        self.size.push(particle.size);
        self.rotation.push(particle.rotation);
        self.spin.push(particle.spin);
        self.first_frame.push(particle.first_frame);
    }

    /// Gives the position and the velocity of each particle to `step`.
    pub(crate) fn move_each(&mut self, mut step: impl FnMut(&mut Vec3, &mut Vec3)) {
        for (position, velocity) in self.position.iter_mut().zip(&mut self.velocity) {
            step(position, velocity);
        }
    }

    /// Gives the position, the velocity, the start size and the rotation of each particle to
    /// `change`.
    pub(crate) fn change_each(
        &mut self,
        mut change: impl FnMut(&mut Vec3, &mut Vec3, &mut f32, &mut f32),
    ) {
        for index in 0..self.age.len() {
            change(
                &mut self.position[index],
                &mut self.velocity[index],
                &mut self.size[index],
                &mut self.rotation[index],
            );
        }
    }

    /// Turns each particle by its spin times `scale` at its life fraction, for `dt`.
    pub(crate) fn turn_each(&mut self, dt: f32, scale: impl Fn(f32) -> f32) {
        for index in 0..self.rotation.len() {
            let life = self.age[index] / self.lifetime[index];
            self.rotation[index] += self.spin[index] * scale(life) * dt;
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
                self.rotation.swap(kept, index);
                self.spin.swap(kept, index);
                self.first_frame.swap(kept, index);
                kept += 1;
            }
        }
        self.age.truncate(kept);
        self.lifetime.truncate(kept);
        self.seed.truncate(kept);
        self.position.truncate(kept);
        self.velocity.truncate(kept);
        self.size.truncate(kept);
        self.rotation.truncate(kept);
        self.spin.truncate(kept);
        self.first_frame.truncate(kept);
    }
}
