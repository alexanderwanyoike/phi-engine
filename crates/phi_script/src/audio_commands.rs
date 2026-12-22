//! The script commands that change the master volume and the buses. They have no script sound
//! IDs, so `ScriptSounds` does not take part.

use phi_audio::{apply_audio_command, AudioCommand, BusName, FadeSeconds, SetBusArgs, Volume};
use phi_core::World;

use crate::script_sounds::SoundCommandError;
use crate::wire_audio::{SetBusCommand, StopBusCommand};

pub(crate) fn set_bus(world: &mut World, command: &SetBusCommand) -> Result<(), SoundCommandError> {
    let args = SetBusArgs {
        bus: BusName::new(&command.bus)?,
        volume: command.volume.map(Volume::new).transpose()?,
        muted: command.muted,
        seconds: FadeSeconds::new(command.seconds)?,
    };
    apply_audio_command(world, AudioCommand::SetBus(args))?;
    Ok(())
}

pub(crate) fn set_volume(world: &mut World, volume: f32) -> Result<(), SoundCommandError> {
    let volume = Volume::new(volume)?;
    apply_audio_command(world, AudioCommand::SetVolume { volume })?;
    Ok(())
}

pub(crate) fn stop_bus(
    world: &mut World,
    command: &StopBusCommand,
) -> Result<(), SoundCommandError> {
    let bus = BusName::new(&command.bus)?;
    let fade = FadeSeconds::new(command.fade_seconds)?;
    apply_audio_command(world, AudioCommand::StopBus { bus, fade })?;
    Ok(())
}
