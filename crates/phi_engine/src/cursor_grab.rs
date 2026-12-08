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
}
