use std::collections::HashMap;

use phi_asset::{AssetKind, AssetPath, AssetPathError, AssetServer};
use phi_audio::{is_sound_active, PlaySound, Sound, SoundId, SoundIds, StopSound};
use phi_core::World;
use thiserror::Error;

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
}

#[derive(Default)]
pub struct ScriptSounds {
    ids: HashMap<u64, SoundId>,
    frame: u64,
}

impl ScriptSounds {
    pub fn begin_frame(&mut self, world: &World, frame: u64) {
        if self.frame != frame {
            self.ids.retain(|_, id| is_sound_active(world, *id));
            self.frame = frame;
        }
    }

    pub fn play(
        &mut self,
        world: &mut World,
        local_id: u64,
        path: &str,
        volume: f32,
        looped: bool,
    ) -> Result<(), SoundCommandError> {
        if !volume.is_finite() || volume < 0.0 {
            return Err(SoundCommandError::Volume(volume));
        }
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
        self.ids.insert(local_id, id);
        world.send_event(PlaySound {
            id,
            sound,
            volume,
            looped,
        });
        Ok(())
    }

    pub fn stop(&mut self, world: &mut World, local_id: u64) {
        if let Some(id) = self.ids.remove(&local_id) {
            world.send_event(StopSound { id });
        }
    }

    pub fn stop_all(self, world: &mut World) {
        for id in self.ids.into_values() {
            world.send_event(StopSound { id });
        }
    }
}
