/// The kinds of error that a page gets from the engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ErrorKind {
    /// A project file is missing.
    MissingFile,
    /// The browser gives no graphics device.
    NoGraphics,
    /// A script failed to load or to step.
    Script,
    /// The engine failed, or a Rust panic occurred.
    Engine,
}

impl ErrorKind {
    /// The name that page scripts read.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::MissingFile => "missing-file",
            Self::NoGraphics => "no-graphics",
            Self::Script => "script",
            Self::Engine => "engine",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ErrorKind;

    #[test]
    fn the_names_are_the_kinds_of_the_typescript_game_error() {
        let names = [
            ErrorKind::MissingFile,
            ErrorKind::NoGraphics,
            ErrorKind::Script,
            ErrorKind::Engine,
        ]
        .map(ErrorKind::name);

        assert_eq!(names, ["missing-file", "no-graphics", "script", "engine"]);
    }
}
