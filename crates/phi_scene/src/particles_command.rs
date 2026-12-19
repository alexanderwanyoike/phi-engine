use phi_asset::AssetServer;
use phi_core::{Entity, World};

use crate::{
    BurstParticlesArgs, EmitterDesc, EmitterPatch, Image, Particles, ParticlesError,
    ParticlesState, SceneCommandResult, SceneError, SetParticleEmitterArgs, SetParticlesArgs,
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
    if args.reset {
        particles.emitters.clear();
    }
    if let Some(playing) = args.playing {
        let finished = world
            .get_component::<ParticlesState>(entity)
            .is_some_and(|state| state.finished);
        if playing && finished {
            particles.restart();
        }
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
    loaded_emitter(world, args.id, &args.emitter)?;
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

pub(crate) fn set_emitter(
    world: &mut World,
    args: SetParticleEmitterArgs,
) -> Result<SceneCommandResult, SceneError> {
    let file = loaded_emitter(world, args.id, &args.emitter)?;
    let current = particles_of(world, args.id)?
        .emitters
        .get(&args.emitter)
        .filter(|_| !args.reset)
        .cloned()
        .unwrap_or_default();
    let mut patch = match &args.set {
        Some(set) => current.merged(set),
        None => current,
    };
    // The check needs no image handle, so a refused patch starts no image load.
    if let Some(file) = file {
        patch
            .apply(&file)
            .check("set")
            .map_err(|error| ParticlesError::BadPatch(error.to_string()))?;
    }
    if let Some(image) = args.set.as_ref().and_then(|set| set.image.as_ref()) {
        let path = image.asset_path().to_string();
        let server = world
            .get_resource_mut::<AssetServer>()
            .ok_or_else(|| SceneError::ImageAssetStore(path.clone()))?;
        patch.image_handle = Some(server.load::<Image>(&path)?);
    }
    let emitters = &mut particles_of(world, args.id)?.emitters;
    if patch == EmitterPatch::default() {
        emitters.remove(&args.emitter);
    } else {
        emitters.insert(args.emitter, patch);
    }
    Ok(SceneCommandResult::Updated { id: args.id })
}

/// The emitter of the effect file, when the effect is loaded. The effect file checks the name
/// when it loads, so a command checks it only when the effect is loaded.
fn loaded_emitter(
    world: &mut World,
    id: u64,
    emitter: &str,
) -> Result<Option<EmitterDesc>, SceneError> {
    let effect = particles_of(world, id)?.effect;
    let Some(server) = world.get_resource::<AssetServer>() else {
        return Ok(None);
    };
    let Some(loaded) = server.get(effect) else {
        return Ok(None);
    };
    if let Some(desc) = loaded.emitters().iter().find(|desc| desc.name == emitter) {
        return Ok(Some(desc.clone()));
    }
    let known: Vec<String> = loaded
        .emitters()
        .iter()
        .map(|desc| desc.name.clone())
        .collect();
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
