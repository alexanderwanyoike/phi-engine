//! The files of the player: the save slots of one game, in memory or in files.

mod back_end;
mod device_name;
mod envelope;
#[cfg(not(target_arch = "wasm32"))]
mod game_folder;
mod save_data;
#[cfg(not(target_arch = "wasm32"))]
mod save_folder;
mod save_name;
mod save_name_error;
mod save_slot;
mod slot_id;
mod storage;
mod storage_error;
mod storage_target;
mod stored_copy;

#[cfg(not(target_arch = "wasm32"))]
pub use game_folder::game_folder;
pub use save_data::SaveData;
pub use save_name::SaveName;
pub use save_name_error::SaveNameError;
pub use save_slot::SaveSlot;
pub use slot_id::SlotId;
pub use storage::Storage;
pub use storage_error::StorageError;
pub use storage_target::StorageTarget;
pub use stored_copy::StoredCopy;
