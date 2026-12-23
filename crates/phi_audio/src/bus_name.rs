use serde::{Deserialize, Serialize};
use thiserror::Error;

const MAX_LENGTH: usize = 32;

/// The name of an audio bus of `[audio.buses]`, such as `music`: 1 to 32 letters, digits, `_` or
/// `-`, starting with a letter.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String")]
pub struct BusName(String);

impl BusName {
    /// # Errors
    /// Gives an error for a name that breaks the rule.
    pub fn new(name: &str) -> Result<Self, BusNameError> {
        let starts_with_letter = name.starts_with(|first: char| first.is_ascii_alphabetic());
        let valid = name.chars().all(|character| {
            character.is_ascii_alphanumeric() || character == '_' || character == '-'
        });
        if starts_with_letter && valid && name.len() <= MAX_LENGTH {
            Ok(Self(name.to_owned()))
        } else {
            Err(BusNameError(name.to_owned()))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for BusName {
    type Error = BusNameError;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        Self::new(&name)
    }
}

#[derive(Debug, Error, PartialEq)]
#[error(
    "{0:?} needs 1 to {MAX_LENGTH} letters, digits, _ or -, starting with a letter, such as music."
)]
pub struct BusNameError(String);
