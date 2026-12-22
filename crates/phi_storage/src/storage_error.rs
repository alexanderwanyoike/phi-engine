use std::io::ErrorKind;
use std::num::NonZeroU32;

use phi_json::JsonError;
use thiserror::Error;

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
    #[error("cannot save {0}: the file there is damaged. Delete the slot first")]
    Damaged(SlotId),
    #[error("cannot save {0}: a newer version of Phi wrote the file there. Delete the slot first")]
    NewerEnvelope(SlotId),
    #[error("cannot save {id}: Phi cannot read the file there ({reason}). {}", file_advice(*reason))]
    Unreadable { id: SlotId, reason: ErrorKind },
    #[error(
        "cannot change {id}: Phi cannot list the folder {folder} ({reason}). {}, then start the \
         game again",
        folder_advice(*reason)
    )]
    Unlisted {
        id: SlotId,
        folder: String,
        reason: ErrorKind,
    },
    /// The log has the full error with the path, which can have the name of the user.
    #[error("cannot write {id}: {reason}")]
    Write { id: SlotId, reason: ErrorKind },
    #[error("cannot delete {id}: {reason}")]
    Delete { id: SlotId, reason: ErrorKind },
}

/// What the user can do about a file that Phi cannot read. The file can be good, so a delete is
/// the last option.
fn file_advice(reason: ErrorKind) -> &'static str {
    match reason {
        ErrorKind::FileTooLarge => {
            "Start a newer version of the game. If it also cannot read the file, delete the slot"
        }
        _ => {
            "Close other programs that use the file or correct its permissions, then start the \
             game again"
        }
    }
}

fn folder_advice(reason: ErrorKind) -> &'static str {
    match reason {
        // The folder is a link, because its name is in the list.
        ErrorKind::NotFound => "Connect the drive that has the folder",
        ErrorKind::NotADirectory => "Move the file with this name to a different folder",
        _ => "Close other programs that use the folder or correct its permissions",
    }
}
