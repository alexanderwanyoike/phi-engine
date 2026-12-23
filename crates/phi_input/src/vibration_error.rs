use std::fmt;

/// A value of a pulse that is out of its range. Each variant has the value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VibrationError {
    /// A motor level that is not from 0 to 1.
    Level(f32),
    /// A time that is not more than 0 and at most 5 seconds.
    Seconds(f32),
}

impl fmt::Display for VibrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Level(level) => write!(f, "a level must be from 0 to 1, but it is {level}"),
            Self::Seconds(seconds) => write!(
                f,
                "a pulse must have more than 0 and at most 5 seconds, but it has {seconds}"
            ),
        }
    }
}

impl std::error::Error for VibrationError {}
