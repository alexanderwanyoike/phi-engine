use phi_asset::AssetServer;
use phi_core::{Entity, World};

use crate::{
    BurstParticlesArgs, Particles, ParticlesError, SceneCommandResult, SceneError, SetParticlesArgs,
};

pub(crate) fn set(
    world: &mut World,
    args: SetParticlesArgs,
) -> Result<SceneCommandResult, SceneError> {
    let entity = Entity::from_u64(args.id);
    if !world.is_alive(entity) {
        return Err(SceneError::EntityNotFound(args.id));
    }
    let effect = args
        .effect
        .as_ref()
        .map(|path| path.resolve(world))
        .transpose()?;
    let current = world.get_component::<Particles>(entity).cloned();
    let mut particles = match (current, effect) {
        (Some(mut particles), Some(effect)) => {
            // The patches name the emitters of the old effect.
            if particles.effect != effect {
                particles.effect = effect;
                particles.emitters.clear();
            }
            particles
        }
        (Some(particles), None) => particles,
        (None, Some(effect)) => Particles::new(effect),
        (None, None) => return Err(ParticlesError::NoParticles(args.id).into()),
    };
    if let Some(playing) = args.playing {
        particles.playing = playing;
    }
    if let Some(tint) = args.tint {
        particles.tint = tint;
    }
    if let Some(seed) = args.seed {
        particles.seed = Some(seed);
    }
    if let Some(despawn_when_done) = args.despawn_when_done {
        particles.despawn_when_done = despawn_when_done;
    }
    world.insert_component(entity, particles);
    Ok(SceneCommandResult::Updated { id: args.id })
}

pub(crate) fn clear(world: &mut World, id: u64) -> Result<SceneCommandResult, SceneError> {
    particles_of(world, id)?.clear();
    Ok(SceneCommandResult::Updated { id })
}

pub(crate) fn burst(
    world: &mut World,
    args: BurstParticlesArgs,
) -> Result<SceneCommandResult, SceneError> {
    check_emitter(world, args.id, &args.emitter)?;
    particles_of(world, args.id)?.burst(&args.emitter, args.count);
    Ok(SceneCommandResult::Updated { id: args.id })
}

fn particles_of(world: &mut World, id: u64) -> Result<&mut Particles, SceneError> {
    let entity = Entity::from_u64(id);
    if !world.is_alive(entity) {
        return Err(SceneError::EntityNotFound(id));
    }
    world
        .get_component_mut::<Particles>(entity)
        .ok_or(SceneError::Particles(ParticlesError::NoParticles(id)))
}

/// The effect file checks the name when it loads, so a command checks it only when the
/// effect is loaded.
fn check_emitter(world: &mut World, id: u64, emitter: &str) -> Result<(), SceneError> {
    let effect = particles_of(world, id)?.effect;
    let Some(server) = world.get_resource::<AssetServer>() else {
        return Ok(());
    };
    let Some(loaded) = server.get(effect) else {
        return Ok(());
    };
    let known: Vec<String> = loaded
        .emitters()
        .iter()
        .map(|desc| desc.name.clone())
        .collect();
    if known.iter().any(|name| name == emitter) {
        return Ok(());
    }
    let effect = server
        .path(effect)
        .map_or_else(|| format!("effect {}", effect.id()), ToString::to_string);
    Err(ParticlesError::UnknownEmitter {
        effect,
        emitter: emitter.to_owned(),
        known,
    }
    .into())
}
