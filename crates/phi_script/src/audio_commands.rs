//! The script commands that change the master volume and the buses. They have no script sound
//! IDs, so `ScriptSounds` does not take part.

use phi_audio::{apply_audio_command, AudioCommand, BusName, FadeSeconds, SetBusArgs, Volume};
use phi_core::World;

use crate::script_sounds::SoundCommandError;
use crate::wire_audio::SetBusCommand;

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
