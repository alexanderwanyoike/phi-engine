use std::io::ErrorKind;

use thiserror::Error;

use crate::slot_id::SlotId;
use crate::write_state::WriteState;

/// Why Phi did not replace a save. The text has no full path, because the path can have
/// the name of the user. The log has it.
#[derive(Debug, Error)]
pub(crate) enum WriteError {
    #[error("a newer version of the game or of Phi wrote {0}")]
    Newer(SlotId),
    #[error("cannot save {id}: Phi cannot read the files there ({reason})")]
    Read { id: SlotId, reason: ErrorKind },
    #[error(
        "cannot save {0}: a file is there that this game did not read at its start. Start the \
         game again to use it"
    )]
    Unknown(SlotId),
    #[error("cannot save {id}: Phi cannot copy the damaged file there ({reason})")]
    KeepDamaged { id: SlotId, reason: ErrorKind },
    #[cfg(any(target_arch = "wasm32", test))]
    #[error(
        "cannot save {id}: the browser blocks the storage of this page ({reason}). Permit site \
         data for this page in the browser, then load the page again"
    )]
    Blocked { id: SlotId, reason: ErrorKind },
    #[error("cannot write {id}: {reason}")]
    Write { id: SlotId, reason: ErrorKind },
}

impl From<WriteError> for WriteState {
    fn from(error: WriteError) -> Self {
        match error {
            WriteError::Newer(_) => Self::Newer,
            _ => Self::Failed {
                reason: error.to_string(),
            },
        }
    }
}
