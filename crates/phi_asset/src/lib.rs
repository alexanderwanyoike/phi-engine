//! Project asset loading, typed handles and shared data.

mod assets;
#[cfg(not(target_arch = "wasm32"))]
mod dir_reader;
mod error;
mod handle;
#[cfg(not(target_arch = "wasm32"))]
mod held_frames;
mod job;
mod loader;
mod path;
mod plugin;
mod project_path;
mod reader;
mod server;

pub use assets::Assets;
#[cfg(not(target_arch = "wasm32"))]
pub use dir_reader::{read_folder_asset, read_project_asset, DirReader};
#[cfg(not(target_arch = "wasm32"))]
pub use error::WaitError;
pub use error::{AssetError, LoadState, ReadError};
pub use handle::Handle;
#[cfg(not(target_arch = "wasm32"))]
pub use held_frames::{complete_held_loads, step_frames_after_held_loads};
pub use loader::{Asset, AssetDependencies, AssetLoader, DependencyBytes, LoadContext};
pub use path::{AssetKind, AssetPath, AssetPathError};
pub use plugin::{sync_loading_pause, AssetPlugin};
pub use project_path::{ProjectPath, ProjectPathError};
pub use reader::{FileReader, MemoryReader, ReadResult};
pub use server::{AssetListing, AssetServer};
