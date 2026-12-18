use phi_asset::AssetServer;
use phi_core::{Time, World};
use phi_scene::{ParticleEffect, Particles};

use crate::{EffectInstance, ParticleWorld};

/// Steps each effect by the frame time.
pub(crate) fn simulate_particles(world: &mut World) {
    let dt = world
        .get_resource::<Time>()
        .filter(|time| time.paused.is_none())
        .map_or(0.0, |time| time.delta);
    let effects = world
        .get_resource::<AssetServer>()
        .map(AssetServer::assets::<ParticleEffect>)
        .unwrap_or_default();
    let mut entities: Vec<_> = world
        .query::<Particles>()
        .into_iter()
        .map(|(entity, particles)| (entity, particles.effect, particles.seed, particles.playing))
        .collect();
    // The query has the order of a hash map. The entity order gives each new effect the same
    // seed in each run.
    entities.sort_by_key(|(entity, ..)| entity.to_u64());
    let Some(particle_world) = world.get_resource_mut::<ParticleWorld>() else {
        return;
    };
    particle_world
        .instances
        .retain(|entity, _| entities.iter().any(|(live, ..)| live == entity));
    for (entity, effect, seed, playing) in entities {
        let Some(particle_world) = world.get_resource_mut::<ParticleWorld>() else {
            return;
        };
        if !particle_world.instances.contains_key(&entity) {
            // The actions wait on the component until the effect loads.
            let Some(effect) = effects.get(effect) else {
                continue;
            };
            let seed = seed.unwrap_or_else(|| particle_world.next_seed());
            particle_world
                .instances
                .insert(entity, EffectInstance::new(effect, seed));
        }
        let actions = world
            .get_component_mut::<Particles>(entity)
            .map(Particles::take_actions)
            .unwrap_or_default();
        if let Some(instance) = world
            .get_resource_mut::<ParticleWorld>()
            .and_then(|particle_world| particle_world.instances.get_mut(&entity))
        {
            instance.step(dt, playing, &actions);
        }
    }
}
