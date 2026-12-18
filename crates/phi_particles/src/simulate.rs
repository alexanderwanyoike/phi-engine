use phi_asset::AssetServer;
use phi_core::{Entity, Time, World};
use phi_scene::{GlobalTransform2D, GlobalTransform3D, ParticleDraws, ParticleEffect, Particles};

use crate::emitter_pose::EmitterPose;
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
        .map(|(entity, particles)| {
            let Particles {
                effect,
                playing,
                seed,
                tint,
                ..
            } = *particles;
            (entity, effect, seed, playing, tint)
        })
        .collect();
    // The query has the order of a hash map. The entity order gives each new effect the same
    // seed in each run.
    entities.sort_by_key(|(entity, ..)| entity.to_u64());
    // The world lends the resource for the step, because a step also takes the actions of
    // the components.
    let Some(mut particle_world) = world.remove_resource::<ParticleWorld>() else {
        return;
    };
    particle_world
        .instances
        .retain(|entity, _| entities.iter().any(|(live, ..)| live == entity));
    let mut draws = ParticleDraws::default();
    for (entity, effect, seed, playing, tint) in entities {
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
        if let Some(instance) = particle_world.instances.get_mut(&entity) {
            instance.step(dt, playing, &actions, pose(world, entity));
            instance.write_draws(entity, tint, &mut draws);
            world.insert_component(entity, instance.state(playing));
        }
    }
    world.insert_resource(particle_world);
    world.insert_resource(draws);
}

fn pose(world: &World, entity: Entity) -> EmitterPose {
    if let Some(global) = world.get_component::<GlobalTransform3D>(entity) {
        return (*global).into();
    }
    world
        .get_component::<GlobalTransform2D>(entity)
        .map_or(EmitterPose::ORIGIN, |global| (*global).into())
}
