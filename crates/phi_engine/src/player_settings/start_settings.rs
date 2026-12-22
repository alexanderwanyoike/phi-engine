use phi_core::World;
use phi_render::{DisplayControl, DisplaySettings, GraphicsSettings, RenderPreference};
use phi_ui::UiViewport;

use crate::render_level_option::reset_level;
use crate::ProjectManifest;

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
            display: manifest.display,
            graphics: manifest.graphics,
            level: manifest.render.level,
        }
    }
}

impl StartSettings {
    /// Puts the settings back. `phi.toml` has no text scale, so the interface gives its own.
    pub(super) fn restore(self, world: &mut World) {
        world
            .resource_or_default::<DisplayControl>()
            .reset(self.display);
        world.insert_resource(self.graphics);
        reset_level(world, self.level);
        world.resource_or_default::<UiViewport>().text_scale = UiViewport::default().text_scale;
    }
}
