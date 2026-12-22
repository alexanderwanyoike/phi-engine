/// What the mixer needs to know about the file of a sound.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum SoundFile {
    Loading,
    Ready { seconds: f64 },
    Failed,
}
