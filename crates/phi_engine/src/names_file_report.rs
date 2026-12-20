use crate::names_file_state::NamesFileState;

/// The state of `phi-names.d.ts` after a write or a check, with the warnings of the names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamesFileReport {
    pub state: NamesFileState,
    /// Markers that two placements give other times. `phi types` shows them.
    pub warnings: Vec<String>,
}

impl NamesFileReport {
    pub(crate) fn not_typescript() -> Self {
        Self {
            state: NamesFileState::NotTypeScript,
            warnings: Vec::new(),
        }
    }
}
