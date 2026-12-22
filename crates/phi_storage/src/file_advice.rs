use std::io::ErrorKind;

/// What the user can do about a file that Phi cannot read. The file and its backup can be good,
/// and a delete of the slot removes both, so the text does not tell the user to do that.
pub(crate) fn file_advice(reason: ErrorKind) -> &'static str {
    match reason {
        ErrorKind::FileTooLarge => {
            "Start a newer version of the game. If it also cannot read the file, move the file to \
             a different folder, then start the game again"
        }
        // The file or a parent of it is a link. Without a link, there is only no file.
        ErrorKind::NotFound => "Connect the drive that has the file, then start the game again",
        _ => {
            "Close other programs that use the file or correct its permissions, then start the \
             game again"
        }
    }
}
