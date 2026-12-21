use serde::Serialize;

const MAX_LENGTH: usize = 32;

/// The name of an audio bus of `[audio.buses]`, such as `music`: 1 to 32 letters, digits, `_` or
/// `-`, starting with a letter.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(transparent)]
pub struct BusName(String);

impl BusName {
    /// Gives `None` for a name that breaks the rule.
    pub fn new(name: &str) -> Option<Self> {
        let starts_with_letter = name.starts_with(|first: char| first.is_ascii_alphabetic());
        let valid = name
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || letter == '_' || letter == '-');
        (starts_with_letter && valid && name.len() <= MAX_LENGTH).then(|| Self(name.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
