use phi_core::{Color, Vec3};
use phi_scene::{EmitterDesc, EmitterStatus, ParticleDrawKind, ParticleInstance, ParticleSpace};

use crate::direction_sampler::{sample_direction, sample_direction_2d};
use crate::emission_sampler::{sample_shape, sample_shape_2d};
use crate::emitter_clock::EmitterClock;
use crate::emitter_path::EmitterPath;
use crate::emitter_pose::EmitterPose;
use crate::flipbook_frame::flipbook_frame;
use crate::new_particle::NewParticle;
use crate::particle_forces::ParticleForces;
use crate::ribbon::join_ribbon;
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
    /// The emitter prewarms at its next step that plays.
    cold: bool,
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
            cold: true,
        }
    }

    pub fn desc(&self) -> &EmitterDesc {
        &self.desc
    }

    /// A new space moves the live particles into it at `pose`, so they stay where they are
    /// drawn. Before the first step, `pose` is `None` and no particle lives.
    pub(crate) fn set_desc(&mut self, desc: EmitterDesc, pose: Option<&EmitterPose>) {
        if let Some(pose) = pose.filter(|_| desc.space != self.desc.space) {
            self.move_to_space(desc.space, pose);
        }
        self.desc = desc;
    }

    /// Applies the spawn rules of `space` to the live particles: a world particle holds the
    /// transform, the size scale and the 2D rotation of the entity.
    fn move_to_space(&mut self, space: ParticleSpace, pose: &EmitterPose) {
        let (transform, scale, turn) = match space {
            ParticleSpace::World => (pose.transform, pose.size_scale(), pose.turn()),
            ParticleSpace::Local => {
                // A transform with a scale of 0 has no inverse. Its local particles draw at
                // one point with a size of 0, so they keep their values.
                if pose.transform.matrix3.determinant() == 0.0 {
                    return;
                }
                (
                    pose.transform.inverse(),
                    1.0 / pose.size_scale(),
                    -pose.turn(),
                )
            }
        };
        self.store
            .change_each(|position, velocity, size, rotation| {
                *position = transform.transform_point3(*position);
                *velocity = transform.transform_vector3(*velocity);
                *size *= scale;
                *rotation += turn.to_degrees();
            });
    }

    pub fn store(&self) -> &ParticleStore {
        &self.store
    }

    /// Adds one instance for each live particle, in spawn order.
    pub(crate) fn write_instances(
        &self,
        pose: &EmitterPose,
        tint: Color,
        instances: &mut Vec<ParticleInstance>,
    ) {
        let store = &self.store;
        let first = instances.len();
        // A world particle took the scale and the 2D rotation of the entity at its spawn.
        let (scale, turn) = match self.desc.space {
            ParticleSpace::Local => (pose.size_scale(), pose.turn()),
            ParticleSpace::World => (1.0, 0.0),
        };
        for index in 0..store.len() {
            let life = store.ages()[index] / store.lifetimes()[index];
            let (position, velocity) = match self.desc.space {
                ParticleSpace::Local => (
                    pose.transform.transform_point3(store.positions()[index]),
                    pose.transform.transform_vector3(store.velocities()[index]),
                ),
                ParticleSpace::World => (store.positions()[index], store.velocities()[index]),
            };
            let axis = match self.desc.draw {
                ParticleDrawKind::Velocity { stretch } => velocity * stretch,
                _ => Vec3::ZERO,
            };
            let size = store.sizes()[index] * self.desc.size.scale_at(life) * scale;
            let color = self.desc.color.sample(life);
            let alpha = self
                .desc
                .alpha
                .as_ref()
                .map_or(1.0, |alpha| alpha.sample(life));
            let frame = self.desc.flipbook.as_ref().map_or(0.0, |flipbook| {
                flipbook_frame(
                    flipbook,
                    store.first_frames()[index],
                    store.ages()[index],
                    store.lifetimes()[index],
                )
            });
            instances.push(ParticleInstance {
                position_size: [position.x, position.y, position.z, size],
                axis_rotation: [
                    axis.x,
                    axis.y,
                    axis.z,
                    store.rotations()[index].to_radians() + turn,
                ],
                color: [
                    color.r * tint.r,
                    color.g * tint.g,
                    color.b * tint.b,
                    color.a * alpha * tint.a,
                ],
                frame_u: [frame, 0.0, 0.0, 0.0],
            });
        }
        if self.desc.draw == ParticleDrawKind::Ribbon {
            join_ribbon(&mut instances[first..]);
        }
    }

    pub(crate) fn can_spawn(&self, playing: bool) -> bool {
        playing && self.desc.emitting && !self.clock.ended()
    }

    pub(crate) fn status(&self) -> EmitterStatus {
        EmitterStatus {
            name: self.desc.name.clone(),
            emitting: self.desc.emitting,
            count: u32::try_from(self.store.len())
                .expect("the loader limits a store to MAX_PARTICLES"),
        }
    }

    pub(crate) fn clear(&mut self) {
        self.store.clear();
    }

    /// The live particles stay, and the seeds of the next particles go on.
    pub(crate) fn restart(&mut self) {
        self.clock = EmitterClock::default();
        self.remainder = 0.0;
        self.cold = true;
    }

    /// `burst` particles spawn at the end of the step, also when the emitter does not emit.
    pub(crate) fn step(&mut self, dt: f32, playing: bool, burst: u32, path: &EmitterPath) {
        // A paused step does not play, so the prewarm waits for the next step with time.
        if playing && dt > 0.0 && self.cold {
            self.prewarm(&path.current);
        }
        self.advance(dt, playing, burst, path);
        if !playing && self.store.is_empty() {
            self.cold = true;
        }
    }

    /// Runs for `prewarm` seconds in equal steps of at most 1/30 s, as Godot `preprocess`.
    fn prewarm(&mut self, pose: &EmitterPose) {
        self.cold = false;
        let prewarm = self.desc.prewarm;
        let steps = (prewarm * PREWARM_RATE).ceil();
        let path = EmitterPath::still(*pose);
        for _ in 0..steps as u32 {
            self.advance(prewarm / steps, true, 0, &path);
        }
    }

    fn advance(&mut self, dt: f32, playing: bool, burst: u32, path: &EmitterPath) {
        self.store.add_age(dt);
        let forces = self.forces(&path.current);
        self.store
            .move_each(|position, velocity| forces.step(position, velocity, dt));
        let spin = &self.desc.spin_degrees;
        self.store.turn_each(dt, |life| spin.scale_at(life));
        if playing && self.desc.emitting {
            self.emit(dt, path, &forces);
        }
        for _ in 0..burst {
            self.spawn(0.0, &path.current, path.velocity(), &forces);
        }
    }

    /// Forces in the space of the positions. `docs/ARCHITECTURE.md` (Particles) gives the rules
    /// for each space and for 2D.
    fn forces(&self, pose: &EmitterPose) -> ParticleForces {
        let (axis, gravity) = if pose.flat {
            (Vec3::Z, self.desc.gravity.with_z(0.0))
        } else {
            (self.desc.axis.normalize(), self.desc.gravity)
        };
        let (origin, axis) = match self.desc.space {
            ParticleSpace::Local => (Vec3::ZERO, axis),
            ParticleSpace::World => (
                pose.transform.translation.into(),
                pose.transform.transform_vector3(axis).normalize_or_zero(),
            ),
        };
        ParticleForces {
            gravity,
            origin,
            axis,
            radial: self.desc.radial_acceleration,
            tangential: self.desc.tangential_acceleration,
            drag: self.desc.drag,
        }
    }

    fn emit(&mut self, dt: f32, path: &EmitterPath, forces: &ParticleForces) {
        let clock =
            self.clock
                .advance(dt, self.desc.duration, self.desc.looping, &self.desc.bursts);
        // Only the part of the path in the active time counts, as for the rate.
        let moved = if dt > 0.0 {
            path.distance() * clock.active / dt
        } else {
            0.0
        };
        let wanted =
            self.desc.rate * clock.active + self.desc.rate_per_unit * moved + self.remainder;
        // A jump of infinite distance would keep a NaN remainder, and the emitter would stop.
        let wanted = if wanted.is_finite() { wanted } else { 0.0 };
        let count = wanted.floor();
        self.remainder = wanted - count;
        // Spawn k of n is born at (k + 1) / n of the active time, so the step keeps the rest of
        // the frame as its age, as Godot `fract_delta`. It starts from the pose of the emitter
        // at that time, so a fast emitter leaves an even line.
        let n = count as u32;
        for k in 0..n {
            // A far jump with no reset can ask for many more particles than the store holds.
            if self.store.len() >= self.desc.max as usize {
                break;
            }
            let age = dt - (k + 1) as f32 / n as f32 * clock.active;
            self.spawn(age, &path.at_age(age), path.velocity(), forces);
        }
        for (count, age) in clock.bursts {
            for _ in 0..count {
                self.spawn(age, &path.at_age(age), path.velocity(), forces);
            }
        }
    }

    /// Each particle takes its random values in one fixed order from its own seed. So a change
    /// of the rate or of another particle does not change its values.
    fn spawn(
        &mut self,
        age: f32,
        pose: &EmitterPose,
        emitter_velocity: Vec3,
        forces: &ParticleForces,
    ) {
        if self.store.len() >= self.desc.max as usize {
            return;
        }
        let seed = ParticleRng::hash(self.seed.wrapping_add(self.spawned));
        self.spawned = self.spawned.wrapping_add(1);
        let mut rng = ParticleRng::new(seed);
        let lifetime = rng.range(self.desc.lifetime);
        let shape = self.desc.emission_shape;
        let spread = self.desc.spread_degrees;
        let (mut position, direction) = if pose.flat {
            let position = sample_shape_2d(shape, &mut rng);
            (
                position,
                sample_direction_2d(self.desc.direction, spread, &mut rng),
            )
        } else {
            let position = sample_shape(shape, self.desc.axis.normalize(), &mut rng);
            let direction = self.desc.direction.normalize();
            (position, sample_direction(direction, spread, &mut rng))
        };
        let mut velocity = direction * rng.range(self.desc.speed);
        let mut size = rng.range(self.desc.size.start);
        let start_rotation = rng.range(self.desc.rotation_degrees);
        let spin = rng.range(self.desc.spin_degrees.start);
        let mut rotation =
            start_rotation + spin * self.desc.spin_degrees.scale_at(age / lifetime) * age;
        let first_frame = self.desc.flipbook.as_ref().map_or(0.0, |flipbook| {
            if flipbook.random_start {
                let frames = flipbook.frames() as f32;
                (rng.next_f32() * frames).floor().min(frames - 1.0)
            } else {
                flipbook.start_frame as f32
            }
        });
        if self.desc.space == ParticleSpace::World {
            position = pose.transform.transform_point3(position);
            velocity = pose.transform.transform_vector3(velocity)
                + self.desc.inherit_velocity * emitter_velocity;
            size *= pose.size_scale();
            rotation += pose.turn().to_degrees();
        }
        // A particle born inside the step moves for the rest of the step, as Godot
        // `fract_delta`.
        forces.step(&mut position, &mut velocity, age);
        // The particle ended inside the step. It keeps its seed, so the next particles keep
        // their values.
        if age < lifetime {
            self.store.push(NewParticle {
                age,
                lifetime,
                seed,
                position,
                velocity,
                size,
                rotation,
                spin,
                first_frame,
            });
        }
    }
}

const PREWARM_RATE: f32 = 30.0;
