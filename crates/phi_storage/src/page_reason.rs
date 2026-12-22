//! The texts for a player of a browser game, who has no file or folder to correct.

use std::io::ErrorKind;

pub(crate) fn blocked(reason: ErrorKind) -> String {
    format!(
        "the browser blocks the storage of this page ({reason}). Permit site data for this page \
         in the browser, then load the page again"
    )
}

/// The `value` names what the page keeps under the key, such as `the save there`.
pub(crate) fn unreadable(value: &str, reason: ErrorKind) -> String {
    match reason {
        ErrorKind::FileTooLarge => format!(
            "{value} is too large for this version of the game. Start a newer version of the game"
        ),
        _ => format!("the browser cannot read {value} ({reason}). Load the page again"),
    }
}
