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
    let events = world.drain_events::<PlaySound>();
    if !events.is_empty() {
        let assets = world
            .get_resource::<AssetServer>()
            .map(AssetServer::assets::<Sound>)
            .unwrap_or_default();
        for event in events {
            let path = world
                .get_resource::<AssetServer>()
                .and_then(|server| server.path(event.sound))
                .map(ToString::to_string);
            let (Some(path), Some(sound)) = (path.as_deref(), assets.get(event.sound)) else {
                tracing::warn!(sound = event.sound.id(), ?path, "Sound is not ready");
                continue;
            };
            if let Err(error) = world
                .resource_or_default::<AudioOutput>()
                .play_file(event, sound)
            {
                tracing::warn!(%path, %error, "Cannot play sound");
                continue;
            }
            let stats = world.resource_or_default::<AudioStats>();
            stats.total_played += 1;
            stats.last_sound = Some(path.to_owned());
        }
    }
    for StopSound { id } in world.drain_events::<StopSound>() {
        world.resource_or_default::<AudioOutput>().stop(id);
    }
}
