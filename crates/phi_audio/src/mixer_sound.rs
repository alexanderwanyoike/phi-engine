use phi_asset::Handle;

use crate::level::Level;
use crate::sound_file::SoundFile;
use crate::{BusName, Sound, SoundState};

pub(crate) struct MixerSound {
    pub(crate) sound: Handle<Sound>,
    pub(crate) bus: Option<BusName>,
    pub(crate) level: Level,
    pub(crate) looped: bool,
    pub(crate) state: SoundState,
    /// Seconds of play on the frame clock. One-shots end at the duration of the file.
    pub(crate) elapsed: f64,
}

impl MixerSound {
    /// Advances the sound by one frame. Returns false when the sound ends.
    pub(crate) fn update(
        &mut self,
        delta: f32,
        started: bool,
        file: &impl Fn(Handle<Sound>) -> SoundFile,
    ) -> bool {
        self.level.advance(delta);
        if self.state == SoundState::Waiting {
            match file(self.sound) {
                SoundFile::Loading => return true,
                SoundFile::Failed => return false,
                SoundFile::Ready { .. } if !started => return true,
                SoundFile::Ready { .. } => self.state = SoundState::Playing,
            }
        }
        match self.state {
            SoundState::Waiting => true,
            SoundState::Playing => {
                // A sound that starts in this frame plays during this frame too.
                self.elapsed += f64::from(delta);
                self.looped
                    || match file(self.sound) {
                        SoundFile::Ready { seconds } => self.elapsed < seconds,
                        SoundFile::Loading | SoundFile::Failed => true,
                    }
            }
            SoundState::Stopping => self.level.is_fading(),
        }
    }
}
