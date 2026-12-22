use std::path::PathBuf;

use phi_render::RenderPreference;

/// What a caller can change for one run of a project.
#[derive(Debug, Clone, Default)]
pub struct RunOptions {
    /// The highest rendering level, in place of the level in the settings.
    pub level: Option<RenderPreference>,
    /// The folder that keeps the saves and the settings of the game. With no folder, a game window
    /// uses the files of the player, and a run with no window writes no file.
    pub saves: Option<PathBuf>,
}
