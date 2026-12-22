use phi_asset::Handle;

use crate::fade::CLOCK_TOLERANCE;
use crate::level::Level;
use crate::sound_event::EndReason;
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
    /// Advances the sound by one frame. Returns the reason when the sound ends.
    pub(crate) fn update(
        &mut self,
        delta: f32,
        started: bool,
        file: &impl Fn(Handle<Sound>) -> SoundFile,
    ) -> Step {
        self.level.advance(delta);
        let mut step = Step::default();
        if self.state == SoundState::Waiting {
            match file(self.sound) {
                SoundFile::Failed => return step.end(EndReason::Failed),
                // The browser drops a one-shot that comes before the first press.
                _ if !started && !self.looped => return step.end(EndReason::Finished),
                SoundFile::Loading => return step,
                SoundFile::Ready { .. } if !started => return step,
                SoundFile::Ready { seconds } => {
                    self.state = SoundState::Playing;
                    self.duration = seconds;
                    step.started = true;
                }
            }
        }
        match self.state {
            SoundState::Waiting => step,
            SoundState::Playing => {
                // A sound that starts in this frame plays during this frame too.
                self.elapsed += f64::from(delta);
                if self.looped || self.elapsed + CLOCK_TOLERANCE < self.duration {
                    step
                } else {
                    step.end(EndReason::Finished)
                }
            }
            SoundState::Stopping if self.level.is_fading() => step,
            SoundState::Stopping => step.end(EndReason::Stopped),
        }
    }
}

/// What happened to a sound in one frame. A short one-shot can start and end in one frame.
#[derive(Debug, Default)]
pub(crate) struct Step {
    pub(crate) started: bool,
    pub(crate) ended: Option<EndReason>,
}

impl Step {
    fn end(mut self, reason: EndReason) -> Self {
        self.ended = Some(reason);
        self
    }
}
