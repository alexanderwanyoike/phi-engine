use phi_core::{Entity, World};

use crate::{Particles, ParticlesError, SceneCommandResult, SceneError, SetParticlesArgs};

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

fn particles_of(world: &mut World, id: u64) -> Result<&mut Particles, SceneError> {
    let entity = Entity::from_u64(id);
    if !world.is_alive(entity) {
        return Err(SceneError::EntityNotFound(id));
    }
    world
        .get_component_mut::<Particles>(entity)
        .ok_or(SceneError::Particles(ParticlesError::NoParticles(id)))
}
