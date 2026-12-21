use std::collections::HashMap;

use phi_asset::{AssetKind, AssetPath, AssetPathError, AssetServer};
use phi_audio::{
    apply_audio_command, is_sound_active, AudioCommand, AudioError, BusName, BusNameError,
    FadeSeconds, FadeSecondsError, PlaySoundArgs, Sound, SoundId, SoundIds, Volume, VolumeError,
};
use phi_core::World;
use thiserror::Error;

use crate::wire_audio::{PlaySoundCommand, WireAudio};
use crate::SoundPaths;

#[derive(Debug, Error)]
pub enum SoundCommandError {
    #[error(transparent)]
    Asset(#[from] AssetPathError),
    #[error("{0}: use a WAV or Ogg file path in assets/")]
    Path(String),
    #[error("{0}: this sound is not in the project")]
    MissingPath(String),
    #[error("Audio.play needs a volume of 0 or more, such as 0.5. It got {0}.")]
    Volume(f32),
    #[error("the script already has a sound with ID {0}")]
    DuplicateId(u64),
    #[error("there are no free sound IDs")]
    NoFreeId,
    #[error(transparent)]
    Audio(#[from] AudioError),
    #[error(transparent)]
    BusName(#[from] BusNameError),
    #[error(transparent)]
    VolumeValue(#[from] VolumeError),
    #[error(transparent)]
    Seconds(#[from] FadeSecondsError),
}

#[derive(Default)]
pub struct ScriptSounds {
    ids: HashMap<u64, SoundId>,
    frame: u64,
    /// The audio data of the last step that the scripts accepted.
    accepted: Option<WireAudio>,
}

impl ScriptSounds {
    pub fn begin_frame(&mut self, world: &World, frame: u64) {
        if self.frame != frame {
            self.ids.retain(|_, id| is_sound_active(world, *id));
            self.frame = frame;
        }
    }

    /// The audio data for the next step: in the first step, after a change, and again after a
    /// failed step, because the scripts can hold values that Rust did not get.
    pub(crate) fn snapshot(&self, world: &World, last_step_failed: bool) -> Option<WireAudio> {
        let audio = WireAudio::read(world);
        (last_step_failed || self.accepted.as_ref() != Some(&audio)).then_some(audio)
    }

    pub(crate) fn accept(&mut self, audio: Option<WireAudio>) {
        if audio.is_some() {
            self.accepted = audio;
        }
    }

    pub fn play(
        &mut self,
        world: &mut World,
        command: &PlaySoundCommand,
    ) -> Result<(), SoundCommandError> {
        let (local_id, path) = (command.id, command.path.as_str());
        let volume =
            Volume::new(command.volume).map_err(|_| SoundCommandError::Volume(command.volume))?;
        let asset = AssetPath::new(path)?;
        if asset.kind()? != AssetKind::Sound || asset.label().is_some() {
            return Err(SoundCommandError::Path(path.to_owned()));
        }
        if world
            .get_resource::<SoundPaths>()
            .is_some_and(|paths| !paths.contains(path))
        {
            return Err(SoundCommandError::MissingPath(path.to_owned()));
        }
        let bus = command.bus.as_deref().map(BusName::new).transpose()?;
        if self.ids.contains_key(&local_id) {
            return Err(SoundCommandError::DuplicateId(local_id));
        }
        let sound = world
            .resource_or_default::<AssetServer>()
            .load::<Sound>(path)?;
        let id = world
            .resource_or_default::<SoundIds>()
            .allocate()
            .ok_or(SoundCommandError::NoFreeId)?;
        apply_audio_command(
            world,
            AudioCommand::Play(PlaySoundArgs {
                id,
                sound,
                bus,
                volume,
                looped: command.looped,
                fade_in: FadeSeconds::ZERO,
            }),
        )?;
        self.ids.insert(local_id, id);
        Ok(())
    }

    pub fn stop(&mut self, world: &mut World, local_id: u64) {
        if let Some(id) = self.ids.remove(&local_id) {
            stop(world, id);
        }
    }

    pub fn stop_all(self, world: &mut World) {
        for id in self.ids.into_values() {
            stop(world, id);
        }
    }
}

fn stop(world: &mut World, id: SoundId) {
    let command = AudioCommand::Stop {
        id,
        fade: FadeSeconds::ZERO,
    };
    apply_audio_command(world, command).expect("a stop has no bus, so it cannot fail");
}
