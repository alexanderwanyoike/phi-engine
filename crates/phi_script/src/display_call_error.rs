use phi_render::{Confirm, DisplayError, WindowSize};
use serde::Serialize;

/// An error of `Display.apply()` with the names of the script API.
#[derive(Debug, Serialize)]
pub(crate) struct DisplayCallError {
    kind: ErrorKind,
    message: String,
}

/// The class of the error in JavaScript.
#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
enum ErrorKind {
    Error,
    Range,
}

impl DisplayCallError {
    pub(crate) fn no_step() -> Self {
        Self {
            kind: ErrorKind::Error,
            message: "A display call needs an active script phase.".to_owned(),
        }
    }

    pub(crate) fn unreadable(error: &serde_json::Error) -> Self {
        Self::range(format!("Display.apply {error}."))
    }

    fn range(message: String) -> Self {
        Self {
            kind: ErrorKind::Range,
            message,
        }
    }

    fn two_values(message: String) -> Self {
        Self {
            kind: ErrorKind::Error,
            message,
        }
    }
}

impl From<DisplayError> for DisplayCallError {
    fn from(error: DisplayError) -> Self {
        match error {
            DisplayError::WindowMode {
                window_mode,
                supported,
            } => Self::range(format!(
                "Display.apply cannot use the window mode '{window_mode}' here. \
                 Display.supports.windowModes has {}.",
                list(&supported)
            )),
            DisplayError::Mode { mode, first_modes } => Self::range(format!(
                "Display.apply cannot use the mode {mode} here. Display.modes starts with {}.",
                list(&first_modes)
            )),
            DisplayError::Monitor { id, monitors } => {
                let example = monitors
                    .first()
                    .map_or_else(String::new, |id| format!(", such as '{id}'"));
                Self::range(format!(
                    "Display.apply cannot find the monitor '{id}'. Use the id of an item of \
                     Display.monitors{example}."
                ))
            }
            DisplayError::Unsupported(value) => {
                let (value, support) = script_names(value);
                Self::range(format!(
                    "Display.apply cannot change {value} here, because Display.supports.{support} \
                     is false."
                ))
            }
            DisplayError::ModeAndSize => Self::two_values(
                "Display.apply got a mode and a size. mode is for fullscreen and size is for a \
                 window. Use one of them."
                    .to_owned(),
            ),
            DisplayError::OtherWindowMode {
                value,
                needs,
                window_mode,
            } => Self::two_values(format!(
                "Display.apply got a {value} and the window mode '{window_mode}'. {value} is for \
                 '{needs}'. Use one of them."
            )),
            DisplayError::Size => Self::range(format!(
                "Display.apply needs a size with a width and a height of 1 to {} pixels, such as \
                 {{ width: 1280, height: 720 }}.",
                WindowSize::MAX_SIDE
            )),
            DisplayError::ConfirmSeconds(seconds) => Self::range(format!(
                "Display.apply needs a confirmSeconds from {} to {} seconds, such as {}. It got \
                 {seconds}.",
                Confirm::MIN_SECONDS,
                Confirm::MAX_SECONDS,
                Confirm::DEFAULT_SECONDS
            )),
        }
    }
}

/// The names of a value in `DisplayPatch` and in `DisplaySupport` of the scripts.
fn script_names(value: &'static str) -> (&'static str, &'static str) {
    match value {
        "mode" => ("mode", "modes"),
        "size" => ("size", "sizes"),
        "monitor" => ("monitor", "monitors"),
        "frame_limit" => ("frameLimit", "frameLimit"),
        same => (same, same),
    }
}

fn list(items: &[impl ToString]) -> String {
    let items: Vec<String> = items.iter().map(ToString::to_string).collect();
    items.join(", ")
}
