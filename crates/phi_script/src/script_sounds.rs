use std::collections::BTreeMap;

use phi_asset::{AssetPathError, AssetServer};
use phi_audio::{
    apply_audio_command, AudioCommand, AudioError, AudioMixer, BusName, BusNameError, FadeSeconds,
    FadeSecondsError, PlaySoundArgs, Sound, SoundId, SoundIds, SoundPath, SoundPathError,
    SoundState, Volume, VolumeError,
};
use phi_core::World;
use thiserror::Error;

use crate::wire_audio::{PlaySoundCommand, WireAudio, WireSound};
use crate::SoundPaths;

#[derive(Debug, Error)]
pub enum SoundCommandError {
    #[error(transparent)]
    Asset(#[from] AssetPathError),
    #[error(transparent)]
    Path(#[from] SoundPathError),
    #[error("{0}: this sound is not in the project")]
    MissingPath(String),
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
    /// The sounds of this session by script ID, until the scripts accept a step that tells them
    /// that the sound ended.
    sounds: BTreeMap<u64, ScriptSound>,
    /// The audio data of the last step that the scripts accepted, with no ended sounds.
    accepted: Option<WireAudio>,
}

struct ScriptSound {
    /// `None` for a play that Rust refused, so that the scripts learn that it ended.
    id: Option<SoundId>,
    /// The last volume of the sound in the mixer.
    volume: f32,
}

impl ScriptSound {
    /// Keeps the volume of the sound in the mixer, and gives it. `None` when the sound ended.
    fn keep_volume(&mut self, mixer: Option<&AudioMixer>) -> Option<f32> {
        let volume = self.id.and_then(|id| mixer?.sound_volume(id));
        if let Some(volume) = volume {
            self.volume = volume;
        }
        volume
    }
}

impl ScriptSounds {
    /// Keeps the last mixer volume of each sound, so that an ended sound reports it. Gives the
    /// audio data for the next step: in the first step, after a change, and again after a failed
    /// step, because the scripts can hold values that Rust did not get.
    pub(crate) fn refresh(&mut self, world: &World, last_step_failed: bool) -> Option<WireAudio> {
        let mixer = world.get_resource::<AudioMixer>();
        let sounds = self
            .sounds
            .iter_mut()
            .map(|(&id, sound)| {
                let volume = sound.id.and_then(|id| mixer?.sound_volume(id));
                if let Some(volume) = volume {
                    sound.volume = volume;
                }
                let state = sound.id.and_then(|id| mixer?.sound_state(id));
                WireSound {
                    id,
                    volume: sound.volume,
                    playing: volume.is_some(),
                    stopping: state == Some(SoundState::Stopping),
                }
            })
            .collect();
        let audio = WireAudio::read(world, sounds);
        (last_step_failed || self.accepted.as_ref() != Some(&audio)).then_some(audio)
    }

    /// An audio command can end at the accepted state in its frame, such as a set to 0 and a short
    /// fade back, while the getters of the scripts keep the set. So the next step sends the state.
    pub(crate) fn resend(&mut self) {
        self.accepted = None;
    }

    /// The scripts forget the ended sounds of the accepted step, so they leave the list.
    pub(crate) fn accept(&mut self, audio: Option<WireAudio>) {
        let Some(mut audio) = audio else {
            return;
        };
        for id in audio.remove_ended() {
            self.sounds.remove(&id);
        }
        self.accepted = Some(audio);
    }

    pub fn play(
        &mut self,
        world: &mut World,
        command: &PlaySoundCommand,
    ) -> Result<(), SoundCommandError> {
        if self.sounds.contains_key(&command.id) {
            return Err(SoundCommandError::DuplicateId(command.id));
        }
        let started = start(world, command);
        let sound = ScriptSound {
            id: started.as_ref().ok().copied(),
            volume: 0.0,
        };
        self.sounds.insert(command.id, sound);
        self.keep_volume(world, command.id);
        started.map(|_| ())
    }

    /// A stop of a sound that ended does nothing.
    pub fn stop(
        &self,
        world: &mut World,
        local_id: u64,
        fade_seconds: f32,
    ) -> Result<(), SoundCommandError> {
        let fade = FadeSeconds::new(fade_seconds)?;
        if let Some(id) = self.mixer_id(local_id) {
            stop(world, id, fade);
        }
        Ok(())
    }

    /// A volume change of a sound that ended does nothing.
    pub fn set_volume(
        &mut self,
        world: &mut World,
        local_id: u64,
        volume: f32,
        seconds: f32,
    ) -> Result<(), SoundCommandError> {
        let volume = Volume::new(volume)?;
        let seconds = FadeSeconds::new(seconds)?;
        if let Some(id) = self.mixer_id(local_id) {
            let command = AudioCommand::SetSoundVolume {
                id,
                volume,
                seconds,
            };
            apply_audio_command(world, command)?;
            self.keep_volume(world, local_id);
        }
        Ok(())
    }

    pub fn stop_all(self, world: &mut World) {
        for id in self.sounds.into_values().filter_map(|sound| sound.id) {
            stop(world, id, FadeSeconds::ZERO);
        }
    }

    /// A tool can stop the sound before the next step, and then the scripts read this volume.
    fn keep_volume(&mut self, world: &World, local_id: u64) {
        if let Some(sound) = self.sounds.get_mut(&local_id) {
            sound.keep_volume(world.get_resource::<AudioMixer>());
        }
    }

    fn mixer_id(&self, local_id: u64) -> Option<SoundId> {
        self.sounds.get(&local_id).and_then(|sound| sound.id)
    }
}

fn start(world: &mut World, command: &PlaySoundCommand) -> Result<SoundId, SoundCommandError> {
    let path = command.path.as_str();
    let volume = Volume::new(command.volume)?;
    SoundPath::new(path)?;
    if world
        .get_resource::<SoundPaths>()
        .is_some_and(|paths| !paths.contains(path))
    {
        return Err(SoundCommandError::MissingPath(path.to_owned()));
    }
    let bus = command.bus.as_deref().map(BusName::new).transpose()?;
    let fade_in = FadeSeconds::new(command.fade_in_seconds)?;
    // Before the file load and the ID, so a play that fails changes nothing.
    if let (Some(bus), Some(mixer)) = (&bus, world.get_resource::<AudioMixer>()) {
        mixer.check_bus(bus)?;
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
            fade_in,
        }),
    )?;
    Ok(id)
}

fn stop(world: &mut World, id: SoundId, fade: FadeSeconds) {
    let command = AudioCommand::Stop { id, fade };
    apply_audio_command(world, command).expect("a stop has no bus, so it cannot fail");
}
