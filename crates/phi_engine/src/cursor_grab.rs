use std::fmt::Display;

use phi_input::{Cursor, CursorState};
use winit::window::CursorGrabMode;

// The fallback follows Bevy v0.20.1 attempt_grab (MIT or Apache-2.0).
fn attempt_grab<E>(mut set_grab: impl FnMut(CursorGrabMode) -> Result<(), E>) -> Result<(), E> {
    set_grab(CursorGrabMode::Locked).or_else(|_| set_grab(CursorGrabMode::Confined))
}

#[derive(Default)]
pub(crate) struct CursorGrab {
    applied: CursorState,
}

impl CursorGrab {
    pub(crate) fn apply<E: Display>(
        &mut self,
        cursor: &mut Cursor,
        focused: bool,
        mut set_grab: impl FnMut(CursorGrabMode) -> Result<(), E>,
        mut set_visible: impl FnMut(bool),
    ) -> bool {
        let mut started = false;
        if cursor.take_lock_request() {
            if focused {
                if let Err(error) = attempt_grab(&mut set_grab) {
                    tracing::warn!(%error, "Unable to grab cursor; using a hidden cursor");
                }
                cursor.lock_started();
                started = true;
            } else {
                cursor.lock_ended();
            }
        }

        let state = cursor.state();
        if state != self.applied {
            if self.applied == CursorState::Locked && state != CursorState::Locked {
                if let Err(error) = set_grab(CursorGrabMode::None) {
                    tracing::warn!(%error, "Unable to release cursor");
                }
            }
            set_visible(matches!(state, CursorState::Free | CursorState::Pending));
            self.applied = state;
        }
        started
    }
}

#[cfg(test)]
mod tests {
    use phi_input::{Cursor, CursorMode, CursorState};
    use winit::window::CursorGrabMode;

    use super::{attempt_grab, CursorGrab};

    #[test]
    fn a_refused_locked_grab_tries_confined() {
        let mut attempts = Vec::new();
        let result = attempt_grab(|mode| {
            attempts.push(mode);
            if mode == CursorGrabMode::Locked {
                Err("unsupported")
            } else {
                Ok(())
            }
        });
        assert_eq!(result, Ok(()));
        assert_eq!(attempts, [CursorGrabMode::Locked, CursorGrabMode::Confined]);
    }

    #[test]
    fn the_host_waits_without_focus_and_applies_each_cursor_state() {
        let mut cursor = Cursor::default();
        cursor.use_window_host();
        cursor.set_mode(CursorMode::Locked, true);
        let mut host = CursorGrab::default();
        let mut attempts = Vec::new();
        let mut visibility = Vec::new();
        let mut grab = |mode| {
            attempts.push(mode);
            Ok::<(), &str>(())
        };
        let mut visible = |value| visibility.push(value);
        assert!(!host.apply(&mut cursor, false, &mut grab, &mut visible));
        assert_eq!(cursor.state(), CursorState::Pending);
        cursor.try_lock_again();
        assert!(host.apply(&mut cursor, true, &mut grab, &mut visible));
        assert_eq!(cursor.state(), CursorState::Locked);
        cursor.set_mode(CursorMode::Hidden, true);
        assert!(!host.apply(&mut cursor, true, &mut grab, &mut visible));
        cursor.set_mode(CursorMode::Free, true);
        assert!(!host.apply(&mut cursor, true, &mut grab, &mut visible));
        assert_eq!(attempts, [CursorGrabMode::Locked, CursorGrabMode::None]);
        assert_eq!(visibility, [true, false, false, true]);
    }

    #[test]
    fn a_failed_grab_hides_the_cursor_and_keeps_mouse_look_available() {
        let mut cursor = Cursor::default();
        cursor.use_window_host();
        cursor.set_mode(CursorMode::Locked, true);
        let mut host = CursorGrab::default();
        let mut attempts = Vec::new();
        let mut visibility = Vec::new();
        let mut grab = |mode| {
            attempts.push(mode);
            Err::<(), &str>("unsupported")
        };
        let mut visible = |value| visibility.push(value);
        assert!(host.apply(&mut cursor, true, &mut grab, &mut visible));
        assert_eq!(cursor.state(), CursorState::Locked);
        assert!(!host.apply(&mut cursor, true, &mut grab, &mut visible));
        assert_eq!(attempts, [CursorGrabMode::Locked, CursorGrabMode::Confined]);
        assert_eq!(visibility, [false]);
    }

    #[test]
    fn an_ended_lock_releases_the_grab_until_the_player_requests_it_again() {
        let mut cursor = Cursor::default();
        cursor.use_window_host();
        cursor.set_mode(CursorMode::Locked, true);
        let mut host = CursorGrab::default();
        let mut attempts = Vec::new();
        let mut visibility = Vec::new();
        let mut grab = |mode| {
            attempts.push(mode);
            Ok::<(), &str>(())
        };
        let mut visible = |value| visibility.push(value);
        assert!(host.apply(&mut cursor, true, &mut grab, &mut visible));
        cursor.lock_ended();
        assert!(!host.apply(&mut cursor, false, &mut grab, &mut visible));
        assert_eq!(cursor.state(), CursorState::Pending);
        assert!(!host.apply(&mut cursor, true, &mut grab, &mut visible));
        cursor.try_lock_again();
        assert!(host.apply(&mut cursor, true, &mut grab, &mut visible));
        assert_eq!(
            attempts,
            [
                CursorGrabMode::Locked,
                CursorGrabMode::None,
                CursorGrabMode::Locked
            ]
        );
        assert_eq!(visibility, [false, true, false]);
    }
}
