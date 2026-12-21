use phi_asset::{AssetServer, Handle, LoadState};
use phi_core::World;

use crate::sound_warnings::SoundWarnings;
use crate::{AudioCommand, AudioError, AudioMixer, PlaySoundArgs, Sound, SoundId};

/// True while the sound waits, plays or stops with a fade in the mixer.
pub fn is_sound_active(world: &World, id: SoundId) -> bool {
    world
        .get_resource::<AudioMixer>()
        .is_some_and(|mixer| mixer.is_active(id))
}

/// Changes the mixer at once, so a getter after the command gives the new value. An app with no
/// `AudioPlugin` has no mixer, so a command does nothing there.
pub fn apply_audio_command(world: &mut World, command: AudioCommand) -> Result<(), AudioError> {
    let Some(mut mixer) = world.remove_resource::<AudioMixer>() else {
        return Ok(());
    };
    let result = apply(world, &mut mixer, command);
    world.insert_resource(mixer);
    result
}

fn apply(
    world: &mut World,
    mixer: &mut AudioMixer,
    command: AudioCommand,
) -> Result<(), AudioError> {
    match command {
        AudioCommand::Play(args) => play(world, mixer, args)?,
        AudioCommand::Stop { id, fade } => mixer.stop(id, fade),
        AudioCommand::SetSoundVolume {
            id,
            volume,
            seconds,
        } => {
            mixer.set_sound_volume(id, volume, seconds);
        }
        AudioCommand::SetVolume { volume } => mixer.set_volume(volume),
        AudioCommand::SetBus(args) => {
            mixer.check_bus(&args.bus)?;
            if let Some(volume) = args.volume {
                mixer.set_bus_volume(&args.bus, volume, args.seconds);
            }
            if let Some(muted) = args.muted {
                mixer.set_bus_muted(&args.bus, muted);
            }
        }
        AudioCommand::StopBus { bus, fade } => {
            mixer.check_bus(&bus)?;
            mixer.stop_bus(&bus, fade);
        }
    }
    Ok(())
}

/// The caller makes the handle with the asset server, so an unknown handle is a fault of the engine,
/// not of the game. Such a sound does not play, and it gives a warning.
fn play(world: &mut World, mixer: &mut AudioMixer, args: PlaySoundArgs) -> Result<(), AudioError> {
    if let Some(bus) = &args.bus {
        mixer.check_bus(bus)?;
    }
    let Some((path, state)) = known_sound(world.get_resource::<AssetServer>(), args.sound) else {
        return Ok(());
    };
    warn_late(&path, &state, world.resource_or_default::<SoundWarnings>());
    mixer.play(
        args.id,
        args.sound,
        args.bus,
        args.volume,
        args.looped,
        args.fade_in,
    );
    Ok(())
}

/// The path and the load state of a sound, or a warning for an unknown handle.
fn known_sound(server: Option<&AssetServer>, sound: Handle<Sound>) -> Option<(String, LoadState)> {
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
