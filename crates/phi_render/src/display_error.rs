use thiserror::Error;

use crate::display_confirm::Confirm;
use crate::display_mode::DisplayMode;
use crate::window_mode::WindowMode;
use crate::window_size::WindowSize;

/// A display change that the target cannot make. It changes no value.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum DisplayError {
    #[error("the display cannot use the window mode {window_mode} here. It has {}", list(.supported))]
    WindowMode {
        window_mode: WindowMode,
        supported: Vec<WindowMode>,
    },
    /// Gives the first modes of the list.
    #[error("the display has no mode {mode}. The list of modes starts with {}", list(.first_modes))]
    Mode {
        mode: DisplayMode,
        first_modes: Vec<DisplayMode>,
    },
    #[error("the display has no monitor {id:?}. It has {}", list(.monitors))]
    Monitor { id: String, monitors: Vec<String> },
    /// Gives the name of the value in the patch.
    #[error("the display cannot change {0} here")]
    Unsupported(&'static str),
    #[error("mode is for fullscreen and size is for a window. Use one of them")]
    ModeAndSize,
    #[error("{value} is for the window mode {needs} and not for {window_mode}. Use one of them")]
    OtherWindowMode {
        value: &'static str,
        needs: WindowMode,
        window_mode: WindowMode,
    },
    #[error(
        "a window size must have a width and a height of 1 to {} pixels",
        WindowSize::MAX_SIDE
    )]
    Size,
    #[error(
        "the time for a confirm must be from {min} to {max} seconds, such as {default}, and not {0}",
        min = Confirm::MIN_SECONDS,
        max = Confirm::MAX_SECONDS,
        default = Confirm::DEFAULT_SECONDS
    )]
    ConfirmSeconds(f32),
}

fn list(items: &[impl ToString]) -> String {
    let items: Vec<String> = items.iter().map(ToString::to_string).collect();
    items.join(", ")
}
