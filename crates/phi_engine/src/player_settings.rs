use std::path::{Path, PathBuf};

use etcetera::base_strategy::BaseStrategy;
use phi_core::World;
use phi_render::{
    DisplayControl, DisplaySettingsPatch, GraphicsPatch, GraphicsSettings, RenderPreference,
    RenderSettings,
};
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
    config_dir
        .join("phi")
        .join("games")
        .join(folder_name(game_name))
        .join("settings.toml")
}

/// The name of the game as one folder name. Each character other than a letter, a digit, a
/// space, `-` and `_` becomes `_`, so that the name is a correct folder name on Windows, macOS
/// and Linux, and cannot point to a different folder.
fn folder_name(game_name: &str) -> String {
    let name: String = game_name
        .trim()
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || matches!(c, ' ' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if name.is_empty() {
        "_".to_owned()
    } else {
        name
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use phi_core::World;
    use phi_render::{DisplayChange, DisplayControl, DisplaySettings, FrameLimit, WindowMode};

    use super::{player_settings_file, PlayerSettings};
    use crate::project::ProjectError;

    /// A new empty folder for one test.
    fn folder(test: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("phi-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn world_with(settings: DisplaySettings) -> World {
        let mut world = World::new();
        world.insert_resource(DisplayControl::new(settings));
        world
    }

    fn display(world: &World) -> &DisplayControl {
        world.get_resource().expect("the display control")
    }

    fn read(file: &Path, text: &str) -> Result<PlayerSettings, ProjectError> {
        std::fs::write(file, text).unwrap();
        PlayerSettings::read(file)
    }

    #[test]
    fn the_file_is_in_a_folder_with_the_name_of_the_game() {
        let file = player_settings_file(Path::new("/home/a/.config"), "Neon Survivors");

        assert_eq!(
            file,
            Path::new("/home/a/.config/phi/games/Neon Survivors/settings.toml")
        );
    }

    #[test]
    fn a_game_name_cannot_go_out_of_the_games_folder() {
        let config = Path::new("/home/a/.config");

        assert_eq!(
            player_settings_file(config, "../a/b:c"),
            Path::new("/home/a/.config/phi/games/___a_b_c/settings.toml")
        );
        assert_eq!(
            player_settings_file(config, ""),
            Path::new("/home/a/.config/phi/games/_/settings.toml")
        );
    }

    #[test]
    fn a_missing_file_keeps_the_settings_of_the_game() {
        let folder = folder("no-player-settings");
        let game = DisplaySettings {
            vsync: false,
            frame_limit: FrameLimit::try_from(90).unwrap(),
            ..DisplaySettings::default()
        };
        let mut world = world_with(game);

        PlayerSettings::read(&folder.join("settings.toml"))
            .unwrap()
            .apply(&mut world);

        assert_eq!(display(&world).current().settings, game);
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn the_values_of_the_player_replace_only_those_values() {
        let folder = folder("player-settings");
        let mut world = world_with(DisplaySettings {
            vsync: false,
            frame_limit: FrameLimit::try_from(90).unwrap(),
            ..DisplaySettings::default()
        });

        read(
            &folder.join("settings.toml"),
            "[display]\nframe_limit = 0\n",
        )
        .unwrap()
        .apply(&mut world);

        let settings = display(&world).current().settings;
        assert!(!settings.vsync);
        assert_eq!(settings.frame_limit, FrameLimit::NONE);
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn the_file_can_give_the_window_mode() {
        let folder = folder("player-window-mode");
        let mut world = world_with(DisplaySettings::default());

        read(
            &folder.join("settings.toml"),
            "[display]\nwindow_mode = \"fullscreen\"\n",
        )
        .unwrap()
        .apply(&mut world);

        let display = display(&world);
        assert_eq!(display.kept().settings.window_mode, WindowMode::Fullscreen);
        // The player kept this value before, so the start needs no confirm.
        assert_eq!(display.change(), DisplayChange::None);
        let _ = std::fs::remove_dir_all(&folder);
    }

    #[test]
    fn the_player_can_replace_the_maximum_render_level() {
        use phi_render::{RenderPreference, RenderSettings};
        let folder = folder("player-render-level");
        let mut world = world_with(DisplaySettings::default());
        world.insert_resource(RenderSettings {
            level: RenderPreference::Full,
        });
        read(
            &folder.join("settings.toml"),
            "[render]\nlevel = \"standard\"\n",
        )
        .unwrap()
        .apply(&mut world);
        assert_eq!(
            world.get_resource::<RenderSettings>().unwrap().level,
            RenderPreference::Standard
        );
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn the_player_graphics_table_replaces_only_its_values() {
        use phi_render::{GraphicsSettings, Msaa, ShadowQuality};

        let folder = folder("player-graphics");
        let mut world = World::new();
        world.insert_resource(GraphicsSettings {
            msaa: Msaa::Off,
            shadow_quality: ShadowQuality::Low,
            ..GraphicsSettings::default()
        });

        read(&folder.join("settings.toml"), "[graphics]\nfxaa = true\n")
            .unwrap()
            .apply(&mut world);

        assert_eq!(
            world.get_resource::<GraphicsSettings>(),
            Some(&GraphicsSettings {
                msaa: Msaa::Off,
                fxaa: true,
                shadow_quality: ShadowQuality::Low,
                ..GraphicsSettings::default()
            })
        );
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_wrong_file_gives_its_path() {
        let folder = folder("wrong-player-settings");
        let file = folder.join("settings.toml");

        let error = read(&file, "[display]\nvsnyc = false\n").unwrap_err();

        assert!(
            error.to_string().contains(&file.display().to_string()),
            "{error}"
        );
        let _ = std::fs::remove_dir_all(&folder);
    }
}
