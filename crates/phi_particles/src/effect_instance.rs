use glam::Affine3A;
use phi_core::{Color, Entity};
use phi_scene::{ParticleAction, ParticleDraw, ParticleDraws, ParticleEffect, ParticlesState};

use crate::emitter_pose::EmitterPose;
use crate::{EmitterState, ParticleRng};

/// The live emitters of one entity with `Particles`.
#[derive(Debug, Clone)]
pub struct EffectInstance {
    emitters: Vec<EmitterState>,
    pose: EmitterPose,
    /// The effect prewarms at its next step that plays.
    cold: bool,
}

impl EffectInstance {
    pub(crate) fn new(effect: &ParticleEffect, seed: u32) -> Self {
        Self {
            emitters: (0_u32..)
                .zip(effect.emitters())
                .map(|(index, desc)| {
                    EmitterState::new(desc.clone(), ParticleRng::hash(seed.wrapping_add(index)))
                })
                .collect(),
            pose: EmitterPose::ORIGIN,
            cold: true,
        }
    }

    pub fn emitters(&self) -> &[EmitterState] {
        &self.emitters
    }

    /// The world transform of the entity at the last step. The positions of `local` particles
    /// are in this space.
    pub fn transform(&self) -> Affine3A {
        self.pose.transform
    }

    /// Clears first, then steps each emitter, and spawns the bursts of the actions last.
    pub(crate) fn step(
        &mut self,
        dt: f32,
        playing: bool,
        actions: &[ParticleAction],
        pose: EmitterPose,
    ) {
        self.pose = pose;
        let mut bursts = vec![0_u32; self.emitters.len()];
        for action in actions {
            match action {
                ParticleAction::Clear => self.emitters.iter_mut().for_each(EmitterState::clear),
                ParticleAction::Burst { emitter, count } => {
                    match self
                        .emitters
                        .iter()
                        .position(|state| state.desc().name == *emitter)
                    {
                        Some(index) => bursts[index] = bursts[index].saturating_add(*count),
                        None => tracing::warn!(emitter, "the effect has no emitter with this name"),
                    }
                }
            }
        }
        // A paused step does not play, so the prewarm waits for the next step with time.
        if playing && dt > 0.0 && self.cold {
            self.prewarm();
        }
        for (emitter, burst) in self.emitters.iter_mut().zip(bursts) {
            emitter.step(dt, playing, burst, &pose);
        }
        if !playing
            && self
                .emitters
                .iter()
                .all(|emitter| emitter.store().is_empty())
        {
            self.cold = true;
        }
    }

    /// Runs each emitter for its `prewarm` seconds in equal steps of at most 1/30 s, as Godot
    /// `preprocess`.
    fn prewarm(&mut self) {
        self.cold = false;
        for emitter in &mut self.emitters {
            let prewarm = emitter.desc().prewarm;
            let steps = (prewarm * PREWARM_RATE).ceil();
            for _ in 0..steps as u32 {
                emitter.step(prewarm / steps, true, 0, &self.pose);
            }
        }
    }

    pub(crate) fn state(&self, playing: bool) -> ParticlesState {
        let finished = self
            .emitters
            .iter()
            .all(|emitter| !emitter.can_spawn(playing) && emitter.store().is_empty());
        ParticlesState {
            playing,
            finished,
            emitters: self.emitters.iter().map(EmitterState::status).collect(),
        }
    }

    /// Adds a draw for each emitter with live particles.
    pub(crate) fn write_draws(&self, entity: Entity, tint: Color, draws: &mut ParticleDraws) {
        for (index, emitter) in (0_u16..).zip(&self.emitters) {
            if emitter.store().is_empty() {
                continue;
            }
            let start = instance_index(&draws.instances);
            emitter.write_instances(&self.pose, tint, &mut draws.instances);
            let desc = emitter.desc();
            draws.draws.push(ParticleDraw {
                entity,
                emitter: index,
                place: self.pose.place(),
                blend: desc.blend,
                emissive: desc.emissive,
                instances: start..instance_index(&draws.instances),
            });
        }
    }
}

const PREWARM_RATE: f32 = 30.0;

/// A store holds at most 16384 particles and an effect at most 16 emitters, so the index of an
/// instance fits in a `u32` for each entity count that fits in memory.
fn instance_index<T>(instances: &[T]) -> u32 {
    u32::try_from(instances.len()).expect("the instance count fits in a u32")
}
