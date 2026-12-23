//! The browser start point of Phi Engine. A page calls `start` with its canvas, the project
//! files and its callbacks. The engine has no live tools here: no RPC, MCP or netcode.
//!
//! The crate is empty on the desktop, except for the tests of its parts that do not need a
//! browser.

#[cfg(all(
    target_arch = "wasm32",
    any(
        all(feature = "basic", any(feature = "webgl", feature = "webgpu")),
        all(feature = "webgl", feature = "webgpu"),
        not(any(feature = "basic", feature = "webgl", feature = "webgpu"))
    )
))]
compile_error!("phi_web needs exactly one renderer feature: webgl, webgpu or basic.");

#[cfg(any(target_arch = "wasm32", test))]
mod captured_keys;
#[cfg(target_arch = "wasm32")]
mod console_log;
#[cfg(any(target_arch = "wasm32", test))]
mod dom_key_codes;
#[cfg(any(target_arch = "wasm32", test))]
mod error_kind;
#[cfg(target_arch = "wasm32")]
mod game_callbacks;
#[cfg(any(target_arch = "wasm32", test))]
mod game_error;
#[cfg(target_arch = "wasm32")]
mod game_files;
#[cfg(target_arch = "wasm32")]
mod game_handle;
#[cfg(target_arch = "wasm32")]
mod page_listener;
#[cfg(target_arch = "wasm32")]
mod page_report;
#[cfg(target_arch = "wasm32")]
mod panic_report;
#[cfg(all(target_arch = "wasm32", feature = "test_hooks"))]
mod settle;
#[cfg(target_arch = "wasm32")]
mod start;
#[cfg(all(target_arch = "wasm32", feature = "test_hooks"))]
mod test_hooks;
#[cfg(all(target_arch = "wasm32", feature = "test_hooks"))]
mod test_storage;

#[cfg(target_arch = "wasm32")]
pub use console_log::set_log_level;
#[cfg(target_arch = "wasm32")]
pub use start::start;
#[cfg(all(target_arch = "wasm32", feature = "test_hooks"))]
pub use test_hooks::start_stepped;
#[cfg(all(target_arch = "wasm32", feature = "test_hooks"))]
pub use test_storage::TestStorage;
