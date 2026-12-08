use phi_asset::AssetServer;
use phi_core::World;

use crate::{AudioOutput, AudioStats, PlaySound, PlaySoundEvent, Sound, StopSound};

pub(crate) fn update_audio(world: &mut World) {
    world.resource_or_default::<AudioOutput>().prune_finished();
    for PlaySoundEvent(effect) in world.drain_events::<PlaySoundEvent>() {
        world
            .resource_or_default::<AudioOutput>()
            .play_synth(effect);
        let stats = world.resource_or_default::<AudioStats>();
        stats.total_played += 1;
        stats.last_sound = None;
    }
    for event in world.drain_events::<PlaySound>() {
        let sound = world.get_resource::<AssetServer>().and_then(|server| {
            let path = server.path(event.sound)?.to_string();
            let sound = server.assets::<Sound>().get(event.sound)?.clone();
            Some((path, sound))
        });
        let Some((path, sound)) = sound else {
            tracing::warn!(sound = event.sound.id(), "Sound is not ready");
            continue;
        };
        if let Err(error) = world
            .resource_or_default::<AudioOutput>()
            .play_file(event, &sound)
        {
            tracing::warn!(%path, %error, "Cannot play sound");
            continue;
        }
        let stats = world.resource_or_default::<AudioStats>();
        stats.total_played += 1;
        stats.last_sound = Some(path);
    }
    for StopSound { id } in world.drain_events::<StopSound>() {
        world.resource_or_default::<AudioOutput>().stop(id);
    }
}
