use std::io::ErrorKind;

use thiserror::Error;

#[cfg(any(target_arch = "wasm32", test))]
use crate::page_reason;
use crate::slot_id::SlotId;
use crate::write_state::WriteState;

/// Why Phi did not replace a save. The text has no full path, because the path can have
/// the name of the user. The log has it.
#[derive(Debug, Error)]
pub(crate) enum WriteError {
    #[error("a newer version of the game or of Phi wrote {0}")]
    Newer(SlotId),
    #[error("cannot save {id}: Phi cannot read the save there ({reason})")]
    Read { id: SlotId, reason: ErrorKind },
    #[error(
        "cannot save {0}: a save is there that this game did not read at its start. Start the \
         game again to use it"
    )]
    Unknown(SlotId),
    #[error("cannot save {id}: Phi cannot copy the old save there ({reason})")]
    KeepOld { id: SlotId, reason: ErrorKind },
    #[cfg(any(target_arch = "wasm32", test))]
    #[error("cannot save {id}: {}", page_reason::blocked(*reason))]
    Blocked { id: SlotId, reason: ErrorKind },
    /// The value of a key in a page.
    #[cfg(any(target_arch = "wasm32", test))]
    #[error("cannot save {id}: {}", page_reason::unreadable("the save there", *reason))]
    ReadValue { id: SlotId, reason: ErrorKind },
    #[cfg(not(target_arch = "wasm32"))]
    #[error(
        "cannot save {0}: Phi cannot find the home folder of the user, so the save goes away when \
         the game closes"
    )]
    NoUserFolder(SlotId),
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
