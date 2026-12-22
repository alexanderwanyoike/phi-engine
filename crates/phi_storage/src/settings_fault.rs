/// Why the game cannot use a text of the settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsFault {
    /// A newer version of Phi wrote it.
    Newer,
    /// The reason names the field and the line.
    Damaged { reason: String },
}

impl SettingsFault {
    /// The name part for a text that the store keeps: `bad`, `bad-2` and so on, or `newer`.
    pub(crate) fn kept_name(&self, number: u32) -> String {
        let kind = match self {
            Self::Newer => "newer",
            Self::Damaged { .. } => "bad",
        };
        match number {
            1 => kind.to_owned(),
            _ => format!("{kind}-{number}"),
        }
    }
}
