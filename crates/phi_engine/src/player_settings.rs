#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use etcetera::base_strategy::BaseStrategy;
use phi_core::World;
use phi_render::{
    DisplayControl, DisplaySettingsPatch, GraphicsPatch, GraphicsSettings, RenderPreference,
    RenderSettings,
};
use phi_storage::game_folder;
use serde::Deserialize;

use crate::project::ProjectError;

/// The settings file of a player. Its values replace the values of `phi.toml` for this player.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PlayerSettings {
    #[serde(default)]
    display: DisplaySettingsPatch,
    #[serde(default)]
    render: PlayerRenderSettings,
    #[serde(default)]
    graphics: GraphicsPatch,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct PlayerRenderSettings {
    level: Option<RenderPreference>,
}

impl PlayerSettings {
    /// Reads the settings file of the player. A missing file changes no settings.
    pub(crate) fn read(path: &Path) -> Result<Self, ProjectError> {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(source) => {
                return Err(ProjectError::Io {
                    path: path.to_path_buf(),
                    source,
                })
            }
        };
        toml::from_str(&text).map_err(|source| ProjectError::Toml {
            path: path.to_path_buf(),
            source,
        })
    }

    /// Changes the settings in the world, which come from `phi.toml`.
    pub(crate) fn apply(&self, world: &mut World) {
        let mut display = world
            .resource_or_default::<DisplayControl>()
            .current()
            .settings;
        self.display.apply(&mut display);
        world.insert_resource(DisplayControl::new(display));
        self.graphics
            .apply(world.resource_or_default::<GraphicsSettings>());
        if let Some(level) = self.render.level {
            world.resource_or_default::<RenderSettings>().level = level;
        }
    }
}

/// Applies the settings file of the player to the settings of `phi.toml` in the world. A user
/// with no home folder has no settings file.
pub(crate) fn apply_player_settings(
    world: &mut World,
    game_name: &str,
) -> Result<(), ProjectError> {
    let Ok(folders) = etcetera::base_strategy::choose_native_strategy() else {
        tracing::debug!("The user has no home folder, so the game reads no settings file");
        return Ok(());
    };
    let file = player_settings_file(&folders.config_dir(), game_name);
    tracing::info!(path = %file.display(), "Reading the settings file of the player");
    PlayerSettings::read(&file)?.apply(world);
    Ok(())
}

/// The settings file of the player of a game, in the configuration folder of the user, as
/// `phi/games/<game name>/settings.toml`.
pub(crate) fn player_settings_file(config_dir: &Path, game_name: &str) -> PathBuf {
    game_folder(config_dir, game_name).join("settings.toml")
}
