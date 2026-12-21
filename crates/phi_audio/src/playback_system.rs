use std::collections::{BTreeMap, BTreeSet};

use phi_asset::{AssetServer, LoadState};
use phi_core::World;

use crate::{AudioOutput, AudioStats, PlaySound, Sound, SoundId, StopSound};

#[derive(Default)]
struct PendingSounds {
    events: BTreeMap<SoundId, PlaySound>,
    warned: BTreeSet<String>,
    failed: BTreeSet<String>,
}

/// True while the sound waits for its file or has playback that has not ended.
pub fn is_sound_active(world: &World, id: SoundId) -> bool {
    world
        .get_resource::<PendingSounds>()
        .is_some_and(|pending| pending.events.contains_key(&id))
        || world
            .get_resource::<AudioOutput>()
            .is_some_and(|output| output.is_playing(id))
}

pub(crate) fn update_audio(world: &mut World) {
    let output = world.resource_or_default::<AudioOutput>();
    output.prune_finished();
    let started = output.is_started();
    let mut pending = world.remove_resource::<PendingSounds>().unwrap_or_default();
    let stops: BTreeSet<_> = world
        .drain_events::<StopSound>()
        .into_iter()
        .map(|stop| stop.id)
        .collect();
    // A stop cancels the request even if its file is ready in this frame.
    for id in &stops {
        pending.events.remove(id);
    }
    for event in world.drain_events::<PlaySound>() {
        if (started || event.looped) && !stops.contains(&event.id) {
            pending.events.insert(event.id, event);
        }
    }
    if !pending.events.is_empty() {
        let assets = world
            .get_resource::<AssetServer>()
            .map(AssetServer::assets::<Sound>)
            .unwrap_or_default();
        for (id, event) in std::mem::take(&mut pending.events) {
            let Some((path, state)) = world.get_resource::<AssetServer>().and_then(|server| {
                Some((
                    server.path(event.sound)?.to_string(),
                    server.handle_state(event.sound)?,
                ))
            }) else {
                tracing::warn!(sound = event.sound.id(), "Unknown sound handle");
                continue;
            };
            match state {
                LoadState::Loading => {
                    if pending.warned.insert(path.clone()) {
                        tracing::warn!(%path, "Sound is not ready. Call Assets.preload() before play.");
                    }
                    pending.events.insert(id, event);
                }
                LoadState::Ready if !started => {
                    pending.events.insert(id, event);
                }
                LoadState::Ready => {
                    let Some(sound) = assets.get(event.sound) else {
                        tracing::warn!(%path, "Sound data is not available");
                        continue;
                    };
                    let seconds = sound.duration().as_secs_f64();
                    if let Err(error) = world
                        .resource_or_default::<AudioOutput>()
                        .play_file(event, sound, &path)
                    {
                        tracing::warn!(%path, %error, "Cannot play sound");
                        continue;
                    }
                    let stats = world.resource_or_default::<AudioStats>();
                    stats.total_played += 1;
                    stats.last_sound = Some(path);
                    stats.last_sound_seconds = Some(seconds);
                }
                LoadState::Failed(error) => {
                    if pending.failed.insert(path.clone()) {
                        tracing::warn!(%path, %error, "Cannot play sound");
                    }
                }
            }
        }
    }
    for id in stops {
        world.resource_or_default::<AudioOutput>().stop(id);
    }
    world.insert_resource(pending);
}
