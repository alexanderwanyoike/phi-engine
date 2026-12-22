use thiserror::Error;

use crate::display_mode::DisplayMode;

/// A display change that the target cannot make. It changes no value.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum DisplayError {
    /// Gives the first modes of the list.
    #[error("the display has no mode {mode}. The list of modes starts with {}", list(.first_modes))]
    Mode {
        mode: DisplayMode,
        first_modes: Vec<DisplayMode>,
    },
    #[error("the display has no monitor {id:?}. It has {}", list(.monitors))]
    Monitor { id: String, monitors: Vec<String> },
}

fn list(items: &[impl ToString]) -> String {
    let items: Vec<String> = items.iter().map(ToString::to_string).collect();
    items.join(", ")
}
