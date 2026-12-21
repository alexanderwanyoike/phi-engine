use phi_asset::{AssetServer, Handle, LoadState};
use phi_core::{Time, World};

use crate::sound_event::{EndReason, SoundEvent};
use crate::sound_warnings::SoundWarnings;
use crate::{AudioMixer, AudioOutput, AudioStats, Sound};

/// Runs after `update_mixer`, so kira gets the state of the mixer in the same frame.
pub(crate) fn sync_output(world: &mut World) {
    let Some(mut mixer) = world.remove_resource::<AudioMixer>() else {
        return;
    };
    let events = mixer.take_events();
    let delta = world.get_resource::<Time>().map_or(0.0, |time| time.delta);
    let mut output = world.remove_resource::<AudioOutput>().unwrap_or_default();
    let mut warnings = world.remove_resource::<SoundWarnings>().unwrap_or_default();
    let mut stats = world.remove_resource::<AudioStats>().unwrap_or_default();
    if let Some(server) = world.get_resource::<AssetServer>() {
        output.sync_output(&events, &mixer, server, delta);
        for event in &events {
            match *event {
                SoundEvent::Started { sound, .. } => count_play(&mut stats, server, sound),
                SoundEvent::Ended {
                    sound,
                    reason: EndReason::Failed,
                    ..
                } => warn_failed(&mut warnings, server, sound),
                SoundEvent::Ended { .. } => {}
            }
        }
    }
    world.insert_resource(stats);
    world.insert_resource(warnings);
    world.insert_resource(output);
    world.insert_resource(mixer);
}

fn count_play(stats: &mut AudioStats, server: &AssetServer, sound: Handle<Sound>) {
    stats.total_played += 1;
    stats.last_sound = server.path(sound).map(ToString::to_string);
    stats.last_sound_seconds = server
        .get(sound)
        .map(|sound| sound.duration().as_secs_f64());
}

fn warn_failed(warnings: &mut SoundWarnings, server: &AssetServer, sound: Handle<Sound>) {
    let Some(path) = server.path(sound).map(ToString::to_string) else {
        return;
    };
    if !warnings.first_failed(&path) {
        return;
    }
    match server.handle_state(sound) {
        Some(LoadState::Failed(error)) => tracing::warn!(%path, %error, "Cannot play sound"),
        _ => tracing::warn!(%path, "Cannot play sound. The sound data is not available."),
    }
}
