//! The texts for a player of a browser game, who has no file or folder to correct.

use std::io::ErrorKind;

pub(crate) fn blocked(reason: ErrorKind) -> String {
    format!(
        "the browser blocks the storage of this page ({reason}). Permit site data for this page \
         in the browser, then load the page again"
    )
}

pub(crate) fn unreadable(reason: ErrorKind) -> String {
    match reason {
        ErrorKind::FileTooLarge => "the save there is too large for this version of the game. \
                                    Start a newer version of the game"
            .to_owned(),
        _ => format!("the browser cannot read the save there ({reason}). Load the page again"),
    }
}
