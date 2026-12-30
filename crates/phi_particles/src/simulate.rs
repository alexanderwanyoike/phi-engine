use phi_asset::{AssetServer, Assets, Handle};
use phi_core::{Entity, Time, World};
use phi_scene::{
    apply_scene_command, entity_error, patched_emitters, EmitterDesc, GlobalTransform2D,
    GlobalTransform3D, ParticleDraws, ParticleEffect, ParticleSeeds, Particles, ParticlesState,
    SceneCommand,
};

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
    let mut found: Vec<_> = world
        .query::<Particles>()
        .into_iter()
        .map(|(entity, particles)| {
            let Particles {
                effect,
                playing,
                tint,
                despawn_when_done,
                ..
            } = *particles;
            (entity, effect, playing, tint, despawn_when_done)
        })
        .collect();
    // The query has the order of a hash map. The entity order gives a component that code
    // added the same seed in each run, before its effect loads.
    found.sort_by_key(|(entity, ..)| entity.to_u64());
    let mut seeds = world.remove_resource::<ParticleSeeds>().unwrap_or_default();
    let entities: Vec<_> = found
        .into_iter()
        .map(|(entity, effect, playing, tint, despawn_when_done)| {
            let seed = world
                .get_component_mut::<Particles>(entity)
                .expect("the query found the component")
                .take_seed(&mut seeds);
            (entity, effect, seed, playing, tint, despawn_when_done)
        })
        .collect();
    world.insert_resource(seeds);
    // The world lends the resource for the step, because a step also takes the actions of
    // the components.
    let Some(mut particle_world) = world.remove_resource::<ParticleWorld>() else {
        return;
    };
    let gone: Vec<Entity> = particle_world
        .instances
        .keys()
        .filter(|entity| !entities.iter().any(|(live, ..)| live == *entity))
        .copied()
        .collect();
    for entity in gone {
        particle_world.instances.remove(&entity);
        world.remove_component::<ParticlesState>(entity);
    }
    let mut draws = ParticleDraws::default();
    let mut done = Vec::new();
    for (entity, effect, seed, playing, tint, despawn_when_done) in entities {
        let live = particle_world
            .instances
            .get(&entity)
            .is_some_and(|instance| {
                instance.plays(effect, seed, effects.get(effect).map(AsRef::as_ref))
            });
        let patches = &world
            .get_component::<Particles>(entity)
            .expect("the query found the component")
            .emitters;
        if live {
            let instance = particle_world
                .instances
                .get_mut(&entity)
                .expect("the entity has a live instance");
            if let Some((loaded, version)) = loaded(&effects, effect)
                .filter(|(_, version)| !instance.has_values(*version, patches))
            {
                let values = (version, patches.clone());
                instance.set_emitters(values, emitters_of(world, entity, loaded));
            }
        } else {
            particle_world.instances.remove(&entity);
            // The actions wait on the component until the effect loads.
            let Some((loaded, version)) = loaded(&effects, effect) else {
                // With no state, the scripts, RPC and MCP could not tell why nothing draws.
                if let Some(error) = particle_world.load_errors.of(world, effect) {
                    let error = entity_error(world, entity, error);
                    let state = ParticlesState {
                        playing,
                        finished: false,
                        emitters: Vec::new(),
                        error: Some(error),
                    };
                    world.insert_component(entity, state);
                } else {
                    world.remove_component::<ParticlesState>(entity);
                }
                continue;
            };
            let values = (version, patches.clone());
            let emitters = emitters_of(world, entity, loaded);
            particle_world
                .instances
                .insert(entity, EffectInstance::new(effect, seed, values, emitters));
        }
        let (actions, path_reset) = world
            .get_component_mut::<Particles>(entity)
            .map(|particles| (particles.take_actions(), particles.take_path_reset()))
            .unwrap_or_default();
        if let Some(instance) = particle_world.instances.get_mut(&entity) {
            instance.step(dt, playing, &actions, path_reset, pose(world, entity));
            instance.write_draws(entity, tint, &mut draws);
            let mut state = instance.state(playing);
            // The file is a larger fault than a patch, so its error comes first.
            if let Some(error) = particle_world.load_errors.of(world, effect) {
                state.error = Some(entity_error(world, entity, error));
            }
            if state.finished && despawn_when_done {
                done.push(entity);
            }
            world.insert_component(entity, state);
        }
    }
    world.insert_resource(particle_world);
    world.insert_resource(draws);
    for entity in done {
        // The despawn of a finished parent also removed its finished children.
        if !world.is_alive(entity) {
            continue;
        }
        let id = entity.to_u64();
        // As the command queue of ScenePlugin, a refused command is a SceneError event.
        if let Err(error) = apply_scene_command(world, SceneCommand::DespawnEntity { id }) {
            world.send_event(error);
        }
    }
}

fn loaded(
    effects: &Assets<ParticleEffect>,
    effect: Handle<ParticleEffect>,
) -> Option<(&ParticleEffect, u32)> {
    Some((effects.get(effect)?.as_ref(), effects.version(effect)?))
}

fn emitters_of(
    world: &World,
    entity: Entity,
    effect: &ParticleEffect,
) -> (Vec<EmitterDesc>, Option<String>) {
    let (emitters, error) = patched_emitters(world, entity, effect);
    if let Some(error) = &error {
        tracing::warn!("{error}");
    }
    (emitters, error)
}

fn pose(world: &World, entity: Entity) -> EmitterPose {
    if let Some(global) = world.get_component::<GlobalTransform3D>(entity) {
        return (*global).into();
    }
    world
        .get_component::<GlobalTransform2D>(entity)
        .map_or(EmitterPose::ORIGIN, |global| (*global).into())
}
