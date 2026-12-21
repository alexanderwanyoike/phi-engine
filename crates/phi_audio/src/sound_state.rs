/// The life of a sound in the mixer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundState {
    /// The file is not ready, or the browser waits for the first press.
    Waiting,
    Playing,
    /// A stop with a fade. The sound ends at the end of the fade.
    Stopping,
}
