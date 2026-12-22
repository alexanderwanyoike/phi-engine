use crate::settings_fault::SettingsFault;

/// Tells if the game can use a text of the settings. The caller gives it, because the store does
/// not know the form of the settings.
pub type SettingsCheck = fn(&[u8]) -> Result<(), SettingsFault>;

/// Settings for the file.
#[derive(Debug)]
#[cfg_attr(
    target_arch = "wasm32",
    expect(dead_code, reason = "a page does not keep settings yet")
)]
pub(crate) struct SettingsJob {
    pub(crate) text: String,
    pub(crate) check: SettingsCheck,
    /// Why the game did not use the file at its start. A person can correct that file while the
    /// game runs, and the game does not know the new values.
    pub(crate) start_fault: Option<SettingsFault>,
}
