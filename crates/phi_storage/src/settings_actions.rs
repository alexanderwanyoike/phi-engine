use phi_core::World;
use serde_json::Value;

use crate::settings_error::SettingsError;

/// The settings of the player for a crate that cannot see all of them. `phi_engine` gives this
/// resource, because only `phi_engine` knows the display, the graphics, the audio and the
/// interface together.
#[derive(Debug, Clone, Copy)]
pub struct SettingsActions {
    /// The values that `save` writes.
    pub read: fn(&World) -> Value,
    /// Starts the write of the settings. `Storage::settings_state` gives the result.
    pub save: fn(&mut World) -> Result<(), SettingsError>,
    /// Puts the values of `phi.toml` back. It does not save them.
    pub reset: fn(&mut World),
}
