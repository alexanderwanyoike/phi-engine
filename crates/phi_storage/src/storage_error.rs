use std::io::ErrorKind;
use std::num::NonZeroU32;

use phi_json::JsonError;
use thiserror::Error;

use crate::page_reason;
use crate::save_data::SaveData;
use crate::save_name::SaveName;
use crate::slot_id::SlotId;

/// Why the store did not change a slot. The slot stays as it was.
#[derive(Debug, Error)]
pub enum StorageError {
    /// Windows and macOS would use one file for the two names.
    #[error(
        "the save name '{name}' differs from '{existing}' only in upper and lower case. Use \
         '{existing}' or a different name"
    )]
    NameCase { name: SaveName, existing: SaveName },
    #[error(
        "cannot save {id}: the data has {size} bytes, and a slot has at most {}",
        SaveData::MAX_BYTES
    )]
    TooLarge { id: SlotId, size: usize },
    /// Phi could not read this data at the next start.
    #[error("cannot save {id}: {source}")]
    Json { id: SlotId, source: JsonError },
    #[error(
        "cannot save {id} with version {version}: the slot has data of version {stored}. Delete \
         the slot first"
    )]
    OlderVersion {
        id: SlotId,
        version: NonZeroU32,
        stored: NonZeroU32,
    },
    #[error("cannot save {0}: a newer version of Phi wrote this save. Delete the slot first")]
    NewerEnvelope(SlotId),
    #[error("cannot save {id}: Phi cannot read {file} ({reason}). {}", file_advice(*reason))]
    Unreadable {
        id: SlotId,
        /// The file or its backup, inside the folder of the game.
        file: String,
        reason: ErrorKind,
    },
    /// The value of a key in a page.
    #[error("cannot save {id}: {}", page_reason::unreadable(*reason))]
    UnreadableValue { id: SlotId, reason: ErrorKind },
    #[error("cannot change {id}: {}", page_reason::blocked(*reason))]
    Blocked { id: SlotId, reason: ErrorKind },
    #[error("cannot change {id}: {}", unlisted(folder, *reason))]
    Unlisted {
        id: SlotId,
        folder: String,
        reason: ErrorKind,
    },
    #[error(
        "cannot delete {0}: a save is there that this game did not read at its start. Start the \
         game again to use it"
    )]
    Unknown(SlotId),
    /// The log has the full error with the path, which can have the name of the user.
    #[error("cannot delete {id}: {reason}")]
    Delete { id: SlotId, reason: ErrorKind },
}

/// What the user can do about a file that Phi cannot read. The file and its backup can be good,
/// and a delete of the slot removes both, so the text does not tell the user to do that.
fn file_advice(reason: ErrorKind) -> &'static str {
    match reason {
        ErrorKind::FileTooLarge => {
            "Start a newer version of the game. If it also cannot read the file, move the file to \
             a different folder, then start the game again"
        }
        _ => {
            "Close other programs that use the file or correct its permissions, then start the \
             game again"
        }
    }
}

/// Why the store does not know the saves in a folder.
pub(crate) fn unlisted(folder: &str, reason: ErrorKind) -> String {
    format!(
        "Phi cannot list the folder {folder} ({reason}). {}, then start the game again",
        folder_advice(reason)
    )
}

fn folder_advice(reason: ErrorKind) -> &'static str {
    match reason {
        // The folder or a parent of it is a link. Without a link, it is only a game with no saves.
        ErrorKind::NotFound => "Connect the drive that has the folder",
        ErrorKind::NotADirectory => "Move the file with this name to a different folder",
        _ => "Close other programs that use the folder or correct its permissions",
    }
}
