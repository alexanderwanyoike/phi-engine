use std::collections::{BTreeMap, BTreeSet};

use phi_asset::{AssetServer, LoadState};
use phi_core::World;

use crate::{
    AudioMixer, AudioOutput, AudioStats, FadeSeconds, PlaySound, Sound, SoundId, StopSound, Volume,
};

#[derive(Default)]
struct PendingSounds {
    events: BTreeMap<SoundId, PlaySound>,
    warned: BTreeSet<String>,
    failed: BTreeSet<String>,
}

/// True while the sound waits, plays or stops with a fade in the mixer.
pub fn is_sound_active(world: &World, id: SoundId) -> bool {
    world
        .get_resource::<AudioMixer>()
        .is_some_and(|mixer| mixer.is_active(id))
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
    let plays: Vec<_> = world
        .drain_events::<PlaySound>()
        .into_iter()
        .filter(|event| (started || event.looped) && !stops.contains(&event.id))
        .collect();
    feed_mixer(world, &stops, &plays);
    for event in plays {
        pending.events.insert(event.id, event);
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

/// The play and stop events change the mixer until scripts and tools use `apply_audio_command`.
fn feed_mixer(world: &mut World, stops: &BTreeSet<SoundId>, plays: &[PlaySound]) {
    let Some(mixer) = world.get_resource_mut::<AudioMixer>() else {
        return;
    };
    for &id in stops {
        mixer.stop(id, FadeSeconds::ZERO);
    }
    for event in plays {
        // The output refuses a bad volume with a warning when the file is ready.
        if let Ok(volume) = Volume::new(event.volume) {
            mixer.play(
                event.id,
                event.sound,
                None,
                volume,
                event.looped,
                FadeSeconds::ZERO,
            );
        }
    }
}
