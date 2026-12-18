use glam::Affine3A;
use phi_core::Vec3;
use phi_scene::{EmitterDesc, ParticleSpace};

use crate::direction_sampler::sample_direction;
use crate::emission_sampler::sample_shape;
use crate::emitter_clock::EmitterClock;
use crate::particle_forces::ParticleForces;
use crate::{ParticleRng, ParticleStore};

/// One emitter of a live effect.
#[derive(Debug, Clone)]
pub struct EmitterState {
    desc: EmitterDesc,
    store: ParticleStore,
    seed: u32,
    /// The index of the next particle, which gives the seed of that particle.
    spawned: u32,
    /// The part of a particle that the rate gave and that did not spawn yet, as
    /// `spawn_remainder` in bevy_hanabi.
    remainder: f32,
    clock: EmitterClock,
}

impl EmitterState {
    pub(crate) fn new(desc: EmitterDesc, seed: u32) -> Self {
        Self {
            desc,
            store: ParticleStore::default(),
            seed,
            spawned: 0,
            remainder: 0.0,
            clock: EmitterClock::default(),
        }
    }

    pub fn desc(&self) -> &EmitterDesc {
        &self.desc
    }

    pub fn store(&self) -> &ParticleStore {
        &self.store
    }

    pub(crate) fn clear(&mut self) {
        self.store.clear();
    }

    /// `burst` particles spawn at the end of the step, also when the emitter does not emit.
    /// `transform` is the world transform of the emitter in this step.
    pub(crate) fn step(&mut self, dt: f32, playing: bool, burst: u32, transform: &Affine3A) {
        self.store.add_age(dt);
        let forces = self.forces(transform);
        self.store
            .move_each(|position, velocity| forces.step(position, velocity, dt));
        if playing && self.desc.emitting {
            self.emit(dt, transform, &forces);
        }
        for _ in 0..burst {
            self.spawn(0.0, transform, &forces);
        }
    }

    /// Forces in the space of the positions. The origin and the axis of a world emitter follow
    /// its transform, and its gravity stays a world vector, as in Godot.
    fn forces(&self, transform: &Affine3A) -> ParticleForces {
        let axis = self.desc.axis.normalize();
        match self.desc.space {
            ParticleSpace::Local => ParticleForces::new(&self.desc, Vec3::ZERO, axis),
            ParticleSpace::World => ParticleForces::new(
                &self.desc,
                transform.translation.into(),
                transform.transform_vector3(axis).normalize_or_zero(),
            ),
        }
    }

    fn emit(&mut self, dt: f32, transform: &Affine3A, forces: &ParticleForces) {
        let clock =
            self.clock
                .advance(dt, self.desc.duration, self.desc.looping, &self.desc.bursts);
        let wanted = self.desc.rate * clock.active + self.remainder;
        let count = wanted.floor();
        self.remainder = wanted - count;
        // Spawn k of n is born at (k + 1) / n of the active time, so the step keeps the rest of
        // the frame as its age, as Godot `fract_delta`.
        let n = count as u32;
        for k in 0..n {
            self.spawn(
                dt - (k + 1) as f32 / n as f32 * clock.active,
                transform,
                forces,
            );
        }
        for (count, age) in clock.bursts {
            for _ in 0..count {
                self.spawn(age, transform, forces);
            }
        }
    }

    /// Each particle takes its random values in one fixed order from its own seed. So a change
    /// of the rate or of another particle does not change its values.
    fn spawn(&mut self, age: f32, transform: &Affine3A, forces: &ParticleForces) {
        if self.store.len() >= self.desc.max as usize {
            return;
        }
        let seed = ParticleRng::hash(self.seed.wrapping_add(self.spawned));
        self.spawned = self.spawned.wrapping_add(1);
        let mut rng = ParticleRng::new(seed);
        let lifetime = rng.range(self.desc.lifetime);
        let axis = self.desc.axis.normalize();
        let mut position = sample_shape(self.desc.emission_shape, axis, &mut rng);
        let direction = sample_direction(
            self.desc.direction.normalize(),
            self.desc.spread_degrees,
            &mut rng,
        );
        let mut velocity = direction * rng.range(self.desc.speed);
        if self.desc.space == ParticleSpace::World {
            position = transform.transform_point3(position);
            velocity = transform.transform_vector3(velocity);
        }
        // A particle born inside the step moves for the rest of the step, as Godot
        // `fract_delta`.
        forces.step(&mut position, &mut velocity, age);
        // The particle ended inside the step. It keeps its seed, so the next particles keep
        // their values.
        if age < lifetime {
            self.store.push(age, lifetime, seed, position, velocity);
        }
    }
}
