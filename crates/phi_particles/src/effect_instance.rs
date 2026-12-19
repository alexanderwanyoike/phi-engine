use std::collections::BTreeMap;

use glam::Affine3A;
use phi_asset::Handle;
use phi_core::{Color, Entity};
use phi_scene::{
    EmitterDesc, EmitterPatch, ParticleAction, ParticleDraw, ParticleDrawKind, ParticleDraws,
    ParticleEffect, ParticlesState,
};

use crate::emitter_path::EmitterPath;
use crate::emitter_pose::EmitterPose;
use crate::{EmitterState, ParticleRng};

/// The live emitters of one entity with `Particles`.
#[derive(Debug, Clone)]
pub struct EffectInstance {
    effect: Handle<ParticleEffect>,
    seed: u32,
    /// The asset version of the effect file in `emitters`.
    version: u32,
    /// The values of the entity in `emitters`.
    patches: BTreeMap<String, EmitterPatch>,
    emitters: Vec<EmitterState>,
    /// The pose at the last step, and `None` before the first step.
    pose: Option<EmitterPose>,
    /// The first patch of the entity that the effect could not take.
    error: Option<String>,
}

impl EffectInstance {
    pub(crate) fn new(
        effect: Handle<ParticleEffect>,
        seed: u32,
        (version, patches): (u32, BTreeMap<String, EmitterPatch>),
        (emitters, error): (Vec<EmitterDesc>, Option<String>),
    ) -> Self {
        Self {
            effect,
            seed,
            version,
            patches,
            emitters: (0_u32..)
                .zip(emitters)
                .map(|(index, desc)| {
                    EmitterState::new(desc, ParticleRng::hash(seed.wrapping_add(index)))
                })
                .collect(),
            pose: None,
            error,
        }
    }

    /// A new effect or a new seed starts the effect again. So does a reload that changes the
    /// emitter names or their order, because the live emitters pair with the file by index.
    pub(crate) fn plays(
        &self,
        effect: Handle<ParticleEffect>,
        seed: u32,
        loaded: Option<&ParticleEffect>,
    ) -> bool {
        let same_emitters = loaded.is_none_or(|loaded| {
            self.emitters
                .iter()
                .map(|state| &state.desc().name)
                .eq(loaded.emitters().iter().map(|desc| &desc.name))
        });
        self.effect == effect && self.seed == seed && same_emitters
    }

    /// True when the emitters have the values of this file version and these patches.
    pub(crate) fn has_values(
        &self,
        version: u32,
        patches: &BTreeMap<String, EmitterPatch>,
    ) -> bool {
        self.version == version && self.patches == *patches
    }

    /// Gives the emitters new values and keeps their live particles. `emitters` has the
    /// emitters of the same effect, in the same order.
    pub(crate) fn set_emitters(
        &mut self,
        (version, patches): (u32, BTreeMap<String, EmitterPatch>),
        (emitters, error): (Vec<EmitterDesc>, Option<String>),
    ) {
        for (state, desc) in self.emitters.iter_mut().zip(emitters) {
            state.set_desc(desc, self.pose.as_ref());
        }
        self.version = version;
        self.patches = patches;
        self.error = error;
    }

    pub fn emitters(&self) -> &[EmitterState] {
        &self.emitters
    }

    /// The world transform of the entity at the last step. The positions of `local` particles
    /// are in this space.
    pub fn transform(&self) -> Affine3A {
        self.pose.map_or(Affine3A::IDENTITY, |pose| pose.transform)
    }

    /// Clears first, then steps each emitter, and spawns the bursts of the actions last.
    pub(crate) fn step(
        &mut self,
        dt: f32,
        playing: bool,
        actions: &[ParticleAction],
        path_reset: bool,
        pose: EmitterPose,
    ) {
        let previous = self.pose.filter(|_| !path_reset).unwrap_or(pose);
        let path = EmitterPath::new(previous, pose, dt);
        self.pose = Some(pose);
        let mut bursts = vec![0_u32; self.emitters.len()];
        for action in actions {
            match action {
                ParticleAction::Clear => self.emitters.iter_mut().for_each(EmitterState::clear),
                ParticleAction::Restart => {
                    self.emitters.iter_mut().for_each(EmitterState::restart);
                }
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
            emitter.step(dt, playing, burst, &path);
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
            error: self.error.clone(),
        }
    }

    /// Adds a draw for each emitter with live particles.
    pub(crate) fn write_draws(&self, entity: Entity, tint: Color, draws: &mut ParticleDraws) {
        let Some(pose) = &self.pose else {
            return;
        };
        for (index, emitter) in (0_u16..).zip(&self.emitters) {
            if emitter.store().is_empty() {
                continue;
            }
            let start = instance_index(&draws.instances);
            emitter.write_instances(pose, tint, &mut draws.instances);
            let desc = emitter.desc();
            draws.draws.push(ParticleDraw {
                entity,
                emitter: index,
                place: pose.place(),
                blend: desc.blend,
                look: desc.look(),
                quad: pose.quad_kind(desc.draw),
                flipbook: desc
                    .flipbook
                    .filter(|_| desc.draw != ParticleDrawKind::Ribbon)
                    .map(|flipbook| [flipbook.columns, flipbook.rows]),
                emissive: desc.emissive,
                soft_distance: desc.soft_distance,
                instances: start..instance_index(&draws.instances),
            });
        }
    }
}

fn instance_index<T>(instances: &[T]) -> u32 {
    u32::try_from(instances.len()).expect("the instance count fits in a u32")
}
