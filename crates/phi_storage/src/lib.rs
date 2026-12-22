//! The files of the player: the save slots and the settings of one game, in memory, in files or in
//! the storage of a page.

mod back_end;
#[cfg(not(target_arch = "wasm32"))]
mod bad_copy;
#[cfg(any(target_arch = "wasm32", test))]
mod blocked_saves;
#[cfg(any(target_arch = "wasm32", test))]
mod browser_saves;
#[cfg(any(target_arch = "wasm32", test))]
mod browser_settings;
mod device_name;
mod envelope;
#[cfg(test)]
mod fake_page;
mod file_advice;
mod file_end;
#[cfg(not(target_arch = "wasm32"))]
mod file_job;
#[cfg(not(target_arch = "wasm32"))]
mod file_key;
#[cfg(not(target_arch = "wasm32"))]
mod file_saves;
#[cfg(not(target_arch = "wasm32"))]
mod file_text;
#[cfg(not(target_arch = "wasm32"))]
mod folder_sync;
mod game_folder;
#[cfg(any(target_arch = "wasm32", test))]
mod key_store;
mod loaded_save;
#[cfg(not(target_arch = "wasm32"))]
mod locked_file_retry;
mod memory_saves;
#[cfg(not(target_arch = "wasm32"))]
mod new_file;
#[cfg(not(target_arch = "wasm32"))]
mod no_folder_saves;
#[cfg(not(target_arch = "wasm32"))]
mod old_save;
mod opened_saves;
mod page_reason;
#[cfg(target_arch = "wasm32")]
mod page_store;
#[cfg(not(target_arch = "wasm32"))]
mod safe_write;
mod save_data;
#[cfg(not(target_arch = "wasm32"))]
mod save_folder;
mod save_folders;
#[cfg(any(target_arch = "wasm32", test))]
mod save_keys;
mod save_name;
mod save_name_error;
mod save_slot;
mod settings_actions;
mod settings_error;
mod settings_fault;
#[cfg(not(target_arch = "wasm32"))]
mod settings_folder;
mod settings_job;
mod settings_state;
#[cfg(not(target_arch = "wasm32"))]
mod settings_write;
#[cfg(not(target_arch = "wasm32"))]
mod side_file;
mod slot_id;
mod slot_state;
mod storage;
mod storage_error;
mod storage_target;
mod stored_copy;
mod stored_settings;
mod unseen_saves;
#[cfg(any(target_arch = "wasm32", test))]
mod value_replace;
mod write_end;
mod write_error;
mod write_job;
mod write_state;
#[cfg(not(target_arch = "wasm32"))]
mod writer;

pub use device_name::is_device_name;
pub use game_folder::game_folder;
pub use loaded_save::LoadedSave;
pub use save_data::SaveData;
pub use save_name::SaveName;
pub use save_name_error::SaveNameError;
pub use save_slot::SaveSlot;
pub use settings_actions::SettingsActions;
pub use settings_error::SettingsError;
pub use settings_fault::SettingsFault;
pub use settings_job::SettingsCheck;
pub use settings_state::SettingsState;
#[cfg(not(target_arch = "wasm32"))]
pub use side_file::SideFile;
pub use slot_id::SlotId;
pub use slot_state::SlotState;
pub use storage::Storage;
pub use storage_error::StorageError;
pub use storage_target::StorageTarget;
pub use stored_copy::StoredCopy;
pub use unseen_saves::UnseenSaves;
pub use write_state::WriteState;
