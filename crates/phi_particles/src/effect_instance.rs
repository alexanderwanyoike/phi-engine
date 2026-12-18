use glam::Affine3A;
use phi_scene::{ParticleAction, ParticleEffect};

use crate::emitter_pose::EmitterPose;
use crate::{EmitterState, ParticleRng};

/// The live emitters of one entity with `Particles`.
#[derive(Debug, Clone)]
pub struct EffectInstance {
    emitters: Vec<EmitterState>,
    pose: EmitterPose,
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
        for (emitter, burst) in self.emitters.iter_mut().zip(bursts) {
            emitter.step(dt, playing, burst, &pose);
        }
    }
}
