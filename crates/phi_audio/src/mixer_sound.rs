use phi_asset::Handle;

use crate::fade::CLOCK_TOLERANCE;
use crate::level::Level;
use crate::sound_file::SoundFile;
use crate::{BusName, Sound, SoundState};

#[derive(Debug)]
pub(crate) struct MixerSound {
    pub(crate) sound: Handle<Sound>,
    pub(crate) bus: Option<BusName>,
    pub(crate) level: Level,
    pub(crate) looped: bool,
    pub(crate) state: SoundState,
    /// Seconds of play on the frame clock.
    pub(crate) elapsed: f64,
    /// The duration of the file at the start. A reload during the play does not change it.
    pub(crate) duration: f64,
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
                SoundFile::Failed => return false,
                // The browser drops a one-shot that comes before the first press.
                _ if !started => return self.looped,
                SoundFile::Loading => return true,
                SoundFile::Ready { seconds } => {
                    self.state = SoundState::Playing;
                    self.duration = seconds;
                }
            }
        }
        match self.state {
            SoundState::Waiting => true,
            SoundState::Playing => {
                // A sound that starts in this frame plays during this frame too.
                self.elapsed += f64::from(delta);
                self.looped || self.elapsed + CLOCK_TOLERANCE < self.duration
            }
            SoundState::Stopping => self.level.is_fading(),
        }
    }
}
