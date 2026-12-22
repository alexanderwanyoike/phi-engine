/// Why the game cannot use a text of the settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsFault {
    /// A newer version of Phi wrote it.
    Newer,
    /// The reason names the field and the line.
    Damaged { reason: String },
}
