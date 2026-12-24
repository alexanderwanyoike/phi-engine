use std::collections::BTreeMap;

use phi_asset::{AssetError, AssetServer, Handle};
use phi_core::{Color, Entity, Name, World};

use crate::{
    descendants, EmitterDesc, EmitterPatch, ParticleAction, ParticleEffect, ParticleSeeds,
};

/// Plays an effect file on its entity. `phi_particles` simulates the particles.
#[derive(Debug, Clone, PartialEq)]
pub struct Particles {
    pub effect: Handle<ParticleEffect>,
    /// An effect that does not play spawns no particles, and its live particles age.
    pub playing: bool,
    /// With no seed, the effect takes the next value of `ParticleSeeds`.
    pub seed: Option<u32>,
    /// Multiplies the colour of each particle.
    pub tint: Color,
    /// The entity despawns when the effect is finished.
    pub despawn_when_done: bool,
    /// The values of this entity for each emitter, by the name of the emitter.
    pub emitters: BTreeMap<String, EmitterPatch>,
    // Only the methods below add actions, so `phi_particles` takes each action once.
    actions: Vec<ParticleAction>,
    /// Set by a teleport, so that `phi_particles` spawns no particles along the jump.
    path_reset: bool,
    /// The seed from `ParticleSeeds` when `seed` is `None`. Export does not write it.
    default_seed: Option<u32>,
}

impl Particles {
    pub fn new(effect: Handle<ParticleEffect>) -> Self {
        Self {
            effect,
            playing: true,
            seed: None,
            tint: Color::WHITE,
            despawn_when_done: false,
            emitters: BTreeMap::new(),
            actions: Vec::new(),
            path_reset: false,
            default_seed: None,
        }
    }

    pub fn burst(&mut self, emitter: &str, count: u32) {
        self.actions.push(ParticleAction::Burst {
            emitter: emitter.to_owned(),
            count,
        });
    }

    pub fn clear(&mut self) {
        self.actions.push(ParticleAction::Clear);
    }

    pub fn restart(&mut self) {
        self.actions.push(ParticleAction::Restart);
    }

    /// The given seed, or else the default seed. The first call with no seed takes the next
    /// value of `seeds`, and later calls give the same value.
    pub fn take_seed(&mut self, seeds: &mut ParticleSeeds) -> u32 {
        match self.seed {
            Some(seed) => seed,
            None => *self.default_seed.get_or_insert_with(|| seeds.take()),
        }
    }

    /// Gives the actions since the last call, in their order.
    pub fn take_actions(&mut self) -> Vec<ParticleAction> {
        std::mem::take(&mut self.actions)
    }

    /// Gives `true` once after a teleport of the entity or of one of its ancestors.
    pub fn take_path_reset(&mut self) -> bool {
        std::mem::take(&mut self.path_reset)
    }
}

/// Resets the path of the effects on `entity` and on its descendants.
pub(crate) fn reset_particle_paths(world: &mut World, entity: Entity) {
    for entity in std::iter::once(entity).chain(descendants(world, entity)) {
        if let Some(particles) = world.get_component_mut::<Particles>(entity) {
            particles.path_reset = true;
        }
    }
}

/// The emitters of `effect` with the patches of the `Particles` on `entity`. A patch for an
/// emitter that the effect does not have, or a patch that makes a bad emitter, is not used. The
/// first one gives the error.
pub fn patched_emitters(
    world: &World,
    entity: Entity,
    effect: &ParticleEffect,
) -> (Vec<EmitterDesc>, Option<String>) {
    let Some(particles) = world.get_component::<Particles>(entity) else {
        return (effect.emitters().to_vec(), None);
    };
    let unknown = particles.emitters.keys().find(|name| {
        !effect
            .emitters()
            .iter()
            .any(|emitter| emitter.name == **name)
    });
    let (emitters, bad) = effect.patched_emitters(&particles.emitters);
    let error = match unknown {
        Some(name) => {
            let names: Vec<&str> = effect
                .emitters()
                .iter()
                .map(|emitter| emitter.name.as_str())
                .collect();
            Some(format!(
                "{} has no emitter \"{name}\". It has {}.",
                effect_label(world, particles.effect),
                names.join(", ")
            ))
        }
        None => bad.map(|bad| bad.to_string()),
    };
    let error = error.map(|error| entity_error(world, entity, &error));
    (emitters, error)
}

/// The load error of the effect file, or else of the first image that the file links. After a
/// failed reload the effect plays with the last good file, and the error stays until a load is
/// ready.
pub fn effect_load_error(
    server: &AssetServer,
    effect: Handle<ParticleEffect>,
) -> Option<AssetError> {
    server
        .load_error(effect)
        .or_else(|| server.linked_load_error(server.path(effect)?))
}

/// The error with the name and the id of `entity` in front, as each error of `Particles` starts.
pub fn entity_error(world: &World, entity: Entity, error: &dyn std::fmt::Display) -> String {
    format!("{}: {error}", entity_label(world, entity))
}

fn entity_label(world: &World, entity: Entity) -> String {
    let id = entity.to_u64();
    match world.get_component::<Name>(entity) {
        Some(name) => format!("{} (entity {id})", name.0),
        None => format!("entity {id}"),
    }
}

fn effect_label(world: &World, effect: Handle<ParticleEffect>) -> String {
    world
        .get_resource::<AssetServer>()
        .and_then(|server| server.path(effect))
        .map_or_else(|| format!("effect {}", effect.id()), ToString::to_string)
}
