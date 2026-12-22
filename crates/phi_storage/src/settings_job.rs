use crate::settings_fault::SettingsFault;

/// Tells if the game can use a text of the settings. The caller gives it, because the store does
/// not know the form of the settings.
pub type SettingsCheck = fn(&[u8]) -> Result<(), SettingsFault>;

/// Settings for the file or for the page.
#[derive(Debug)]
pub(crate) struct SettingsJob {
    pub(crate) text: String,
    pub(crate) check: SettingsCheck,
    /// Why the game did not use the old settings at its start. A person can correct them while the
    /// game runs, and the game does not know the new values.
    pub(crate) start_fault: Option<SettingsFault>,
}
