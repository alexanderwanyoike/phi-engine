use std::collections::BTreeSet;

use phi_asset::{AssetServer, Handle, LoadState};
use phi_core::World;

use crate::sound_warnings::SoundWarnings;
use crate::{
    AudioCommand, AudioError, AudioMixer, FadeSeconds, PlaySound, Sound, SoundId, StopSound, Volume,
};

/// True while the sound waits, plays or stops with a fade in the mixer.
pub fn is_sound_active(world: &World, id: SoundId) -> bool {
    world
        .get_resource::<AudioMixer>()
        .is_some_and(|mixer| mixer.is_active(id))
}

/// Changes the mixer at once, so a getter after the command gives the new value. An app with no
/// `AudioPlugin` has no mixer, so a command does nothing there.
pub fn apply_audio_command(world: &mut World, command: AudioCommand) -> Result<(), AudioError> {
    let Some(mixer) = world.get_resource_mut::<AudioMixer>() else {
        return Ok(());
    };
    match command {
        AudioCommand::SetBus(args) => {
            mixer.check_bus(&args.bus)?;
            if let Some(volume) = args.volume {
                mixer.set_bus_volume(&args.bus, volume, args.seconds);
            }
            if let Some(muted) = args.muted {
                mixer.set_bus_muted(&args.bus, muted);
            }
        }
    }
    Ok(())
}

/// The play and stop events change the mixer until scripts and tools use `apply_audio_command`.
pub(crate) fn update_audio(world: &mut World) {
    let stops: BTreeSet<_> = world
        .drain_events::<StopSound>()
        .into_iter()
        .map(|stop| stop.id)
        .collect();
    let mut warnings = world.remove_resource::<SoundWarnings>().unwrap_or_default();
    let plays: Vec<_> = world
        .drain_events::<PlaySound>()
        .into_iter()
        .filter(|event| !stops.contains(&event.id))
        .filter_map(|event| {
            let volume = checked_play(world.get_resource::<AssetServer>(), &event, &mut warnings)?;
            Some((event, volume))
        })
        .collect();
    world.insert_resource(warnings);
    let Some(mixer) = world.get_resource_mut::<AudioMixer>() else {
        return;
    };
    for id in stops {
        mixer.stop(id, FadeSeconds::ZERO);
    }
    for (event, volume) in plays {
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

/// Refuses a play with an unknown sound or a bad volume.
fn checked_play(
    server: Option<&AssetServer>,
    event: &PlaySound,
    warnings: &mut SoundWarnings,
) -> Option<Volume> {
    let (path, state) = sound_path(server, event.sound)?;
    let volume = Volume::new(event.volume)
        .inspect_err(|error| tracing::warn!(%path, %error, "Cannot play sound"))
        .ok()?;
    warn_late(&path, &state, warnings);
    Some(volume)
}

/// The path and the load state of a sound, or a warning for an unknown handle.
fn sound_path(server: Option<&AssetServer>, sound: Handle<Sound>) -> Option<(String, LoadState)> {
    let found = server
        .and_then(|server| Some((server.path(sound)?.to_string(), server.handle_state(sound)?)));
    if found.is_none() {
        tracing::warn!(sound = sound.id(), "Unknown sound handle");
    }
    found
}

/// Warns once for each path when the file is not ready.
fn warn_late(path: &str, state: &LoadState, warnings: &mut SoundWarnings) {
    if *state == LoadState::Loading && warnings.first_late(path) {
        tracing::warn!(%path, "Sound is not ready. Call Assets.preload() before play.");
    }
}
