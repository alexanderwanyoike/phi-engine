use phi_engine::{NamesFileState, NAMES_FILE};
use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum NamesFileError {
    #[error("{NAMES_FILE} is missing. Run phi types and commit the file.")]
    Missing,
    #[error("{NAMES_FILE} is out of date. Run phi types and commit the file.")]
    Stale,
}

impl NamesFileError {
    pub(crate) fn check(state: NamesFileState) -> Result<(), Self> {
        match state {
            NamesFileState::Missing => Err(Self::Missing),
            NamesFileState::Stale => Err(Self::Stale),
            NamesFileState::Current | NamesFileState::NotTypeScript => Ok(()),
        }
    }
}
