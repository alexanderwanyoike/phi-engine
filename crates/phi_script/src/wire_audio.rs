use serde::Deserialize;

/// The `play_sound` command. `id` is the script ID of the sound.
#[derive(Debug, Deserialize)]
pub struct PlaySoundCommand {
    pub(crate) id: u64,
    pub(crate) path: String,
    pub(crate) volume: f32,
    #[serde(rename = "loop")]
    pub(crate) looped: bool,
}
