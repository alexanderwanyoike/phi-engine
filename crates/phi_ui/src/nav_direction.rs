use phi_core::Vec2;

use crate::UiAction;

/// A direction in which the focus moves on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NavDirection {
    Up,
    Down,
    Left,
    Right,
}

impl NavDirection {
    pub(crate) const ALL: [Self; 4] = [Self::Up, Self::Down, Self::Left, Self::Right];

    pub(crate) fn action(self) -> UiAction {
        match self {
            Self::Up => UiAction::Up,
            Self::Down => UiAction::Down,
            Self::Left => UiAction::Left,
            Self::Right => UiAction::Right,
        }
    }

    /// The direction in screen pixels, where y goes down.
    pub(crate) fn vector(self) -> Vec2 {
        match self {
            Self::Up => Vec2::NEG_Y,
            Self::Down => Vec2::Y,
            Self::Left => Vec2::NEG_X,
            Self::Right => Vec2::X,
        }
    }
}
