use phi_input::{Cursor, CursorState};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReleaseReason {
    #[default]
    Mode,
    Focus,
    Unrequested,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum PointerLockChange {
    Acquired,
    Released(ReleaseReason),
    Failed,
}

impl PointerLockChange {
    pub(crate) fn apply(self, cursor: &mut Cursor) {
        match self {
            Self::Acquired => cursor.lock_started(),
            Self::Released(reason) => {
                cursor.lock_ended();
                if reason == ReleaseReason::Mode && cursor.state() == CursorState::Pending {
                    cursor.try_lock_again();
                }
            }
            Self::Failed => cursor.lock_ended(),
        }
    }
}
