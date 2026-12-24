use phi_audio::AudioSettings;
use phi_core::World;
use phi_input::{Vibration, VibrationStrength};
use phi_render::{DisplayControl, DisplaySettings, GraphicsSettings, RenderPreference, WindowMode};
use phi_ui::UiViewport;

use crate::render_level_option::reset_level;
use crate::ProjectManifest;

use super::player_audio_settings::PlayerAudioSettings;

/// The settings that the game has with no settings file.
#[derive(Debug, Clone, Copy)]
pub(crate) struct StartSettings {
    display: DisplaySettings,
    graphics: GraphicsSettings,
    level: RenderPreference,
}

impl From<&ProjectManifest> for StartSettings {
    fn from(manifest: &ProjectManifest) -> Self {
        Self {
            display: for_target(manifest.display),
            graphics: manifest.graphics,
            level: manifest.render.level,
        }
    }
}

/// Only the player selects fullscreen on a page, so the mode of `phi.toml` is not used there.
fn for_target(display: DisplaySettings) -> DisplaySettings {
    if cfg!(target_arch = "wasm32") {
        DisplaySettings {
            window_mode: WindowMode::Windowed,
            ..display
        }
    } else {
        display
    }
}

impl StartSettings {
    /// The display that the game starts with.
    pub(crate) fn display_control(self) -> DisplayControl {
        DisplayControl::new(self.display)
    }

    /// Puts the settings back. `phi.toml` has no text scale and no vibration strength, so the
    /// interface and the input give their own.
    pub(super) fn restore(self, world: &mut World) {
        world
            .resource_or_default::<DisplayControl>()
            .reset(self.display);
        world.insert_resource(self.graphics);
        reset_level(world, self.level);
        let audio = world.get_resource::<AudioSettings>();
        if let Some(audio) = audio.map(PlayerAudioSettings::from) {
            audio.apply(world);
        }
        world.resource_or_default::<UiViewport>().text_scale = UiViewport::default().text_scale;
        world
            .resource_or_default::<Vibration>()
            .set_strength(VibrationStrength::default());
    }
}
