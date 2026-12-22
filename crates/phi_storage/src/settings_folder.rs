use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::file_text::{is_broken_link, read_text};
use crate::save_data::SaveData;
use crate::settings_fault::SettingsFault;
use crate::stored_settings::StoredSettings;

/// The folder with the settings file of one game.
#[derive(Debug, Clone)]
pub(crate) struct SettingsFolder {
    path: PathBuf,
}

impl SettingsFolder {
    pub(crate) fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn file(&self) -> PathBuf {
        self.path.join("settings.toml")
    }

    /// The names for a file that the game cannot use are `settings.bad.toml`,
    /// `settings.bad-2.toml` and so on.
    pub(crate) fn kept_file(&self, fault: &SettingsFault, number: u32) -> PathBuf {
        let kind = match fault {
            SettingsFault::Newer => "newer",
            SettingsFault::Damaged { .. } => "bad",
        };
        self.path.join(match number {
            1 => format!("settings.{kind}.toml"),
            _ => format!("settings.{kind}-{number}.toml"),
        })
    }

    pub(crate) fn read(&self) -> StoredSettings {
        let path = self.file();
        let place = path.display().to_string();
        let reason = match read_text(&path) {
            Ok(text) if text.len() > SaveData::MAX_FILE_BYTES => ErrorKind::FileTooLarge,
            Ok(text) => return StoredSettings::Text { text, place },
            Err(error) if error.kind() == ErrorKind::NotFound && !is_broken_link(&path) => {
                return StoredSettings::Absent;
            }
            Err(error) => error.kind(),
        };
        tracing::error!(path = place, %reason, "Cannot read the settings file of the player");
        StoredSettings::Unreadable { reason }
    }
}
