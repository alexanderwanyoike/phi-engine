use std::fmt;
use std::str::FromStr;

use crate::device_name::is_device_name;
use crate::save_name_error::SaveNameError;
use crate::storage_error::StorageError;

/// The name of a save or of a slot. It is also the name of a folder or a file, so the rules
/// keep it inside the folder of the game on each system.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SaveName(String);

impl SaveName {
    const MAX_LENGTH: usize = 64;

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// An error if one of the existing names differs from this name only in case. A person can
    /// copy two such names to a disk on Linux, so a name that exists is always correct.
    pub(crate) fn check_case<'a>(
        &self,
        existing: impl Iterator<Item = &'a Self>,
    ) -> Result<(), StorageError> {
        let mut result = Ok(());
        for existing in existing {
            if existing == self {
                return Ok(());
            }
            if existing.0.eq_ignore_ascii_case(&self.0) {
                result = Err(StorageError::NameCase {
                    name: self.clone(),
                    existing: existing.clone(),
                });
            }
        }
        result
    }
}

impl FromStr for SaveName {
    type Err = SaveNameError;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        let is_correct = (1..=Self::MAX_LENGTH).contains(&name.len())
            && name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'));
        if !is_correct {
            return Err(SaveNameError::Characters(name.to_owned()));
        }
        if is_device_name(name) {
            return Err(SaveNameError::Device(name.to_owned()));
        }
        Ok(Self(name.to_owned()))
    }
}

impl fmt::Display for SaveName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
