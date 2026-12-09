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

/// The browser can end a lock without giving the game an Escape key event.
#[derive(Default)]
pub(crate) struct BrowserEscape {
    locked: bool,
    ended_this_frame: bool,
}

impl BrowserEscape {
    /// Returns true once for a lock end that the player caused.
    pub(crate) fn changed(&mut self, change: PointerLockChange) -> bool {
        match change {
            PointerLockChange::Acquired => {
                self.locked = true;
                false
            }
            PointerLockChange::Released(reason) => {
                let was_locked = std::mem::take(&mut self.locked);
                self.ended_this_frame |= was_locked;
                was_locked && reason == ReleaseReason::Unrequested
            }
            PointerLockChange::Failed => false,
        }
    }

    pub(crate) fn drops_escape(&self) -> bool {
        self.locked || self.ended_this_frame
    }

    pub(crate) fn end_frame(&mut self) {
        self.ended_this_frame = false;
    }
}

#[cfg(test)]
mod tests {
    use phi_input::{Cursor, CursorMode, CursorState};

    use super::{BrowserEscape, PointerLockChange, ReleaseReason};

    #[test]
    fn the_browser_confirms_a_lock_and_a_refusal_leaves_it_pending() {
        let mut cursor = Cursor::default();
        cursor.use_window_host();
        cursor.set_mode(CursorMode::Locked, true);
        assert!(cursor.take_lock_request());
        assert_eq!(cursor.state(), CursorState::Pending);
        PointerLockChange::Acquired.apply(&mut cursor);
        assert_eq!(cursor.state(), CursorState::Locked);
        PointerLockChange::Failed.apply(&mut cursor);
        assert_eq!(cursor.state(), CursorState::Pending);
        assert!(!cursor.take_lock_request());
    }

    #[test]
    fn a_menu_releases_the_lock_and_can_close_before_the_browser_confirms() {
        let mut cursor = Cursor::default();
        cursor.use_window_host();
        cursor.set_mode(CursorMode::Locked, true);
        PointerLockChange::Acquired.apply(&mut cursor);
        cursor.set_menu_open(true);
        assert_eq!(cursor.state(), CursorState::Free);
        cursor.set_menu_open(false);
        assert!(cursor.take_lock_request());
        PointerLockChange::Released(ReleaseReason::Mode).apply(&mut cursor);
        assert!(cursor.take_lock_request());
        PointerLockChange::Acquired.apply(&mut cursor);
        assert_eq!(cursor.state(), CursorState::Locked);
        PointerLockChange::Released(ReleaseReason::Unrequested).apply(&mut cursor);
        assert_eq!(cursor.state(), CursorState::Pending);
        assert!(!cursor.take_lock_request());
        PointerLockChange::Acquired.apply(&mut cursor);
        PointerLockChange::Released(ReleaseReason::Focus).apply(&mut cursor);
        assert_eq!(cursor.state(), CursorState::Pending);
        assert!(!cursor.take_lock_request());
    }
    #[test]
    fn escape_keys_are_dropped_while_locked_and_in_the_frame_of_the_end() {
        let mut escape = BrowserEscape::default();
        assert!(!escape.drops_escape());
        assert!(!escape.changed(PointerLockChange::Acquired));
        assert!(escape.drops_escape());
        escape.end_frame();
        assert!(escape.drops_escape());
        assert!(escape.changed(PointerLockChange::Released(ReleaseReason::Unrequested)));
        assert!(escape.drops_escape());
        assert!(!escape.changed(PointerLockChange::Released(ReleaseReason::Unrequested)));
        escape.end_frame();
        assert!(!escape.drops_escape());
    }

    #[test]
    fn a_mode_change_focus_loss_or_refusal_does_not_give_an_escape_tap() {
        let mut escape = BrowserEscape::default();
        assert!(!escape.changed(PointerLockChange::Failed));
        for reason in [ReleaseReason::Focus, ReleaseReason::Mode] {
            escape.changed(PointerLockChange::Acquired);
            assert!(!escape.changed(PointerLockChange::Released(reason)));
            assert!(escape.drops_escape());
            escape.end_frame();
            assert!(!escape.drops_escape());
        }
    }
}
