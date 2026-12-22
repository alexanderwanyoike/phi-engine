use phi_asset::{AssetServer, Handle};
use phi_core::World;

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
    if !known_sound(world.get_resource::<AssetServer>(), args.sound) {
        return Ok(());
    }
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

/// False, with a warning, for a handle that the asset server does not know.
fn known_sound(server: Option<&AssetServer>, sound: Handle<Sound>) -> bool {
    let known = server
        .is_some_and(|server| server.path(sound).is_some() && server.handle_state(sound).is_some());
    if !known {
        tracing::warn!(sound = sound.id(), "Unknown sound handle");
    }
    known
}
