mod player_audio_settings;
mod player_bus_settings;
mod player_display_settings;
mod player_input_settings;
mod player_render_settings;
mod player_ui_settings;
mod player_vibration;
mod player_volume;
mod short_form;
mod start_settings;
#[cfg(test)]
mod tests;
mod text_scale;

use phi_audio::AudioMixer;
use phi_core::World;
use phi_input::Vibration;
use phi_render::{DisplayControl, GraphicsPatch, GraphicsSettings, RenderSettings};
use phi_storage::{SettingsActions, SettingsError, SettingsFault, Storage};
use phi_ui::UiViewport;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::render_level_option::player_level;
use player_audio_settings::PlayerAudioSettings;
use player_display_settings::PlayerDisplaySettings;
use player_input_settings::PlayerInputSettings;
use player_render_settings::PlayerRenderSettings;
use player_ui_settings::PlayerUiSettings;
pub(crate) use start_settings::StartSettings;

/// The settings file of a player. Its values replace the values of `phi.toml` for this player.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct PlayerSettings {
    /// A file of release 0.13.0 or before has no version, which is version 0.
    version: u32,
    #[serde(skip_serializing_if = "is_default")]
    display: PlayerDisplaySettings,
    graphics: GraphicsPatch,
    #[serde(skip_serializing_if = "is_default")]
    render: PlayerRenderSettings,
    /// It has no value in an app with no mixer.
    #[serde(skip_serializing_if = "is_default")]
    audio: PlayerAudioSettings,
    /// It has no value in an app with no input.
    #[serde(skip_serializing_if = "is_default")]
    input: PlayerInputSettings,
    ui: PlayerUiSettings,
}

/// True for a table with no value. A page has such tables.
fn is_default<T: Default + PartialEq>(table: &T) -> bool {
    *table == T::default()
}

/// Only the version, because a newer file can have names that this version does not know.
#[derive(Default, Deserialize)]
#[serde(default)]
struct FileVersion {
    version: u64,
}

impl PlayerSettings {
    /// Each release that adds a name to the file adds 1. An older game then sees the file as
    /// newer and not as damaged.
    const VERSION: u32 = 3;

    fn parse(text: &[u8]) -> Result<Self, SettingsFault> {
        let damaged = |reason: String| SettingsFault::Damaged { reason };
        let text = std::str::from_utf8(text)
            .map_err(|_| damaged("the file is not UTF-8 text".to_owned()))?;
        match toml::from_str::<FileVersion>(text) {
            Ok(file) if file.version > u64::from(Self::VERSION) => Err(SettingsFault::Newer),
            _ => toml::from_str(text).map_err(|error| damaged(error.to_string())),
        }
    }

    /// The values that this target uses and saves.
    fn for_target(self) -> Self {
        if cfg!(target_arch = "wasm32") {
            self.for_page()
        } else {
            self
        }
    }

    /// The values that a page uses. Its browser gives each frame and has the monitors, and its
    /// loader selects the render level.
    fn for_page(self) -> Self {
        Self {
            display: self.display.for_page(),
            render: PlayerRenderSettings::default(),
            ..self
        }
    }

    /// Changes the settings in the world, which come from `phi.toml`.
    fn apply(&self, world: &mut World) {
        let control = world.resource_or_default::<DisplayControl>();
        let mut display = control.kept().clone();
        self.display.apply(&mut display);
        world.insert_resource(DisplayControl::new(display));
        self.graphics
            .apply(world.resource_or_default::<GraphicsSettings>());
        if let Some(level) = self.render.level {
            world.resource_or_default::<RenderSettings>().level = level;
        }
        self.audio.apply(world);
        self.input.apply(world);
        self.ui.apply(world.resource_or_default::<UiViewport>());
    }
}

impl From<&World> for PlayerSettings {
    /// Gives each value, not only the ones that differ from `phi.toml`, so that an update of
    /// the game does not change a choice of the player. A display change that waits for a
    /// confirm is not a choice yet.
    fn from(world: &World) -> Self {
        let display = world.get_resource::<DisplayControl>();
        let graphics = world.get_resource::<GraphicsSettings>();
        let mixer = world.get_resource::<AudioMixer>();
        let viewport = world.get_resource::<UiViewport>();
        let vibration = world.get_resource::<Vibration>();
        Self {
            version: Self::VERSION,
            display: display
                .map(|display| display.kept().clone())
                .unwrap_or_default()
                .into(),
            graphics: graphics.copied().unwrap_or_default().into(),
            render: PlayerRenderSettings {
                level: Some(player_level(world)),
            },
            audio: mixer.map(PlayerAudioSettings::from).unwrap_or_default(),
            input: vibration.map(PlayerInputSettings::from).unwrap_or_default(),
            ui: (&viewport.copied().unwrap_or_default()).into(),
        }
    }
}

/// Replaces the settings of `phi.toml` in the world with the settings of the store.
pub(crate) fn use_player_settings(world: &mut World) {
    let storage = world.resource_or_default::<Storage>();
    if let Some(settings) = storage.load_settings(PlayerSettings::parse) {
        settings.for_target().apply(world);
    }
}

/// The functions that the scripts and the tools call to read, save and reset the settings.
pub(crate) const SETTINGS_ACTIONS: SettingsActions = SettingsActions { read, save, reset };

fn read(world: &World) -> Value {
    json!(PlayerSettings::from(world).for_target())
}

fn save(world: &mut World) -> Result<(), SettingsError> {
    let settings = PlayerSettings::from(&*world).for_target();
    let text =
        toml::to_string(&settings).map_err(|error| SettingsError::Text(error.to_string()))?;
    let check = |text: &[u8]| PlayerSettings::parse(text).map(drop);
    world
        .resource_or_default::<Storage>()
        .write_settings(text, check)
}

fn reset(world: &mut World) {
    if let Some(start) = world.get_resource::<StartSettings>().copied() {
        start.restore(world);
    }
}
