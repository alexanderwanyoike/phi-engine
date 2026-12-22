use phi_core::World;
use phi_storage::{SaveData, SaveName, SaveNameError, SlotId, Storage, StorageError};
use serde_json::value::RawValue;
use thiserror::Error;

use crate::wire_saves::{
    DeleteSaveCommand, MarkSaveDamagedCommand, WireSaveSlot, WireSaves, WriteSaveCommand,
};

#[derive(Debug, Error)]
pub enum SaveCommandError {
    #[error(transparent)]
    Name(#[from] SaveNameError),
    #[error("the data is not JSON: {0}")]
    Data(#[from] serde_json::Error),
    #[error(transparent)]
    Storage(#[from] StorageError),
}

/// The changes of the store that the scripts have.
#[derive(Default)]
pub(crate) struct ScriptSaves {
    /// The revision of the store in the last step that did not fail.
    accepted: u64,
}

impl ScriptSaves {
    /// Gives `None` if the scripts have the last change.
    pub(crate) fn changes<'a>(&self, world: &'a World) -> Option<WireSaves<'a>> {
        let storage = world.get_resource::<Storage>()?;
        // The scripts need a backup only when an upgrade step throws, and a game has old data at
        // its start. So only their first data has the backups. After a reload of the scripts
        // during a write, this is the backup from before the write. An agent can write old data
        // later, and the backup then comes after the mark of the scripts. Only a developer gets
        // these cases. docs/MCP_SPEC.md (Test a save) describes the last one.
        let with_backup = self.accepted == 0;
        (storage.revision() != self.accepted).then(|| WireSaves {
            files: storage.files().map(SaveName::as_str).collect(),
            slots: storage.slots().map(|(id, _)| id.into()).collect(),
            changed: storage
                .changed_since(self.accepted)
                .map(|(id, slot)| WireSaveSlot::new(storage, id, slot, with_backup))
                .collect(),
            unseen: storage.unseen().into_iter().map(Into::into).collect(),
        })
    }

    pub(crate) fn accept(&mut self, revision: Option<u64>) {
        if let Some(revision) = revision {
            self.accepted = revision;
        }
    }
}

pub(crate) fn write(world: &mut World, command: WriteSaveCommand) -> Result<(), SaveCommandError> {
    let id = slot_id(&command.file, &command.slot)?;
    let data = SaveData {
        version: command.version,
        data: RawValue::from_string(command.data)?,
    };
    warn_or_fail(world.resource_or_default::<Storage>().write(id, data))
}

pub(crate) fn delete(
    world: &mut World,
    command: &DeleteSaveCommand,
) -> Result<(), SaveCommandError> {
    let id = slot_id(&command.file, &command.slot)?;
    warn_or_fail(world.resource_or_default::<Storage>().delete(&id))
}

pub(crate) fn mark_damaged(
    world: &mut World,
    command: &MarkSaveDamagedCommand,
) -> Result<(), SaveCommandError> {
    let id = slot_id(&command.file, &command.slot)?;
    tracing::warn!(save = %id, reason = %command.reason, "The game cannot upgrade this save");
    world.resource_or_default::<Storage>().mark_damaged(&id);
    Ok(())
}

fn slot_id(file: &str, slot: &str) -> Result<SlotId, SaveNameError> {
    Ok(SlotId {
        file: file.parse()?,
        slot: slot.parse()?,
    })
}

/// A file that the store protects or cannot change is not a fault of the scripts, and an error
/// would stop a game in a page. The next step gives the scripts the state of the slot.
fn warn_or_fail(result: Result<(), StorageError>) -> Result<(), SaveCommandError> {
    match result {
        Err(
            error @ (StorageError::NameCase { .. }
            | StorageError::TooLarge { .. }
            | StorageError::Json { .. }),
        ) => Err(error.into()),
        Err(error) => {
            tracing::warn!(%error, "The store did not change the save");
            Ok(())
        }
        Ok(()) => Ok(()),
    }
}
