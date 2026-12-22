use crate::settings_fault::SettingsFault;

/// Tells if the game can use a text of the settings. The caller gives it, because the store does
/// not know the form of the settings.
pub type SettingsCheck = fn(&[u8]) -> Result<(), SettingsFault>;

/// Settings for the file.
#[derive(Debug)]
pub(crate) struct SettingsJob {
    pub(crate) text: String,
    pub(crate) check: SettingsCheck,
}
