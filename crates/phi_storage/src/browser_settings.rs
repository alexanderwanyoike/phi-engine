use std::io::ErrorKind;

use crate::game_folder::folder_name;
use crate::key_store::KeyStore;
use crate::save_data::SaveData;
use crate::settings_error::SettingsError;
use crate::settings_job::SettingsJob;
use crate::stored_settings::StoredSettings;
use crate::value_replace::{replace_value, ReplaceError, UnusedText};

/// The settings of one game in the storage of a page. All games on one web origin share the
/// storage, so the key has the name of its game.
#[derive(Debug)]
pub(crate) struct BrowserSettings {
    key: String,
    /// True after the first save in this run. The value has the settings of the game from then on.
    has_saved: bool,
}

impl BrowserSettings {
    pub(crate) fn new(game: &str) -> Self {
        Self {
            key: format!("phi/{}/settings", folder_name(game)),
            has_saved: false,
        }
    }

    /// The settings at the start of the game.
    pub(crate) fn load(&self, store: &dyn KeyStore) -> StoredSettings {
        match self.read(store) {
            Ok(None) => StoredSettings::Absent,
            Ok(Some(text)) => StoredSettings::Text {
                text: text.into_bytes(),
                place: self.key.clone(),
            },
            Err(reason) => {
                tracing::error!(place = self.key, %reason, "Cannot read the settings of the player");
                StoredSettings::Unreadable { reason }
            }
        }
    }

    /// Replaces the settings. A value whose settings the game does not have first gets a copy
    /// under a free key. It reads the value again, because a different tab can write it while
    /// this game runs.
    pub(crate) fn save(
        &mut self,
        store: &dyn KeyStore,
        job: &SettingsJob,
    ) -> Result<(), SettingsError> {
        let old = self.read(store).map_err(|reason| self.unreadable(reason))?;
        let fault = old.as_ref().and_then(|old| {
            let start_fault = job.start_fault.clone().filter(|_| !self.has_saved);
            (job.check)(old.as_bytes()).err().or(start_fault)
        });
        let key = &self.key;
        let copy_key =
            fault.map(|fault| move |number| format!("{key}.{}", fault.kept_name(number)));
        let unused = old.as_deref().zip(copy_key.as_ref());
        let unused = unused.map(|(text, copy_key)| UnusedText { text, copy_key });
        let copy = replace_value(store, key, &job.text, unused.as_ref())
            .map_err(|error| self.write_error(error))?;
        if let Some(key) = copy {
            tracing::warn!(
                key,
                "The old settings have a new key, because the game did not use them"
            );
        }
        self.has_saved = true;
        Ok(())
    }

    pub(crate) fn unreadable(&self, reason: ErrorKind) -> SettingsError {
        match reason {
            ErrorKind::PermissionDenied => SettingsError::Blocked { reason },
            _ => SettingsError::UnreadableValue {
                key: self.key.clone(),
                reason,
            },
        }
    }

    fn write_error(&self, error: ReplaceError) -> SettingsError {
        let place = self.key.clone();
        match error {
            ReplaceError::KeepOld(reason @ ErrorKind::PermissionDenied)
            | ReplaceError::Write(reason @ ErrorKind::PermissionDenied) => {
                SettingsError::Blocked { reason }
            }
            ReplaceError::KeepOld(reason) => SettingsError::KeepOld { place, reason },
            ReplaceError::Write(reason) => SettingsError::Write { place, reason },
        }
    }

    fn read(&self, store: &dyn KeyStore) -> Result<Option<String>, ErrorKind> {
        match store.get(&self.key)? {
            Some(text) if text.len() > SaveData::MAX_FILE_BYTES => Err(ErrorKind::FileTooLarge),
            text => Ok(text),
        }
    }
}

#[cfg(test)]
mod tests;
