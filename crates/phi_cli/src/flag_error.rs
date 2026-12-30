use thiserror::Error;

/// Why `phi` refuses the arguments of a command. Each text is one full line for the user.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum FlagError {
    #[error("{0}")]
    Unknown(String),
    /// phi gives no arguments to another program, so `--` can only be a mistake.
    #[error("phi takes no \"--\" separator.")]
    Separator,
    #[error("flag \"{0}\" takes no value.")]
    TakesNoValue(&'static str),
    #[error("flag \"{0}\" needs a value.")]
    NeedsValue(&'static str),
    #[error("give {0} only one time")]
    Twice(&'static str),
    #[error("the argument \"{0}\" is not UTF-8 text")]
    NotText(String),
}
