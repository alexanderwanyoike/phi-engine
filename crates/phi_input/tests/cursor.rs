use phi_core::App;
use phi_input::{Cursor, CursorMode, CursorState, InputPhase, InputPlugin, InputSnapshot};

#[test]
fn the_headless_cursor_uses_the_requested_mode_and_menu_rule() {
    let mut cursor = Cursor::default();
    assert_eq!(cursor.mode(), CursorMode::Free);
    assert_eq!(cursor.state(), CursorState::Free);
    cursor.set_mode(CursorMode::Hidden, true);
    assert_eq!(cursor.state(), CursorState::Hidden);
    cursor.set_mode(CursorMode::Locked, true);
    assert_eq!(cursor.state(), CursorState::Locked);
    cursor.set_menu_open(true);
    assert_eq!(cursor.mode(), CursorMode::Locked);
    assert_eq!(cursor.state(), CursorState::Free);
    cursor.set_mode(CursorMode::Locked, false);
    assert_eq!(cursor.state(), CursorState::Locked);
    cursor.set_mode(CursorMode::Locked, true);
    assert_eq!(cursor.state(), CursorState::Free);
    cursor.set_menu_open(false);
    assert_eq!(cursor.state(), CursorState::Locked);
    cursor.set_mode(CursorMode::Free, true);
    assert_eq!(cursor.state(), CursorState::Free);
}

#[test]
fn a_window_lock_waits_for_the_host_and_retries_only_on_request() {
    let mut cursor = Cursor::default();
    cursor.use_window_host();
    cursor.set_mode(CursorMode::Locked, true);
    assert_eq!(cursor.state(), CursorState::Pending);
    assert!(cursor.take_lock_request());
    assert!(
        !cursor.take_lock_request(),
        "the host starts the request only once"
    );
    cursor.try_lock_again();
    assert!(
        !cursor.take_lock_request(),
        "a request that is starting is not repeated"
    );
    cursor.lock_started();
    assert_eq!(cursor.state(), CursorState::Locked);
    assert!(!cursor.take_lock_request());
    cursor.lock_ended();
    assert_eq!(cursor.state(), CursorState::Pending);
    assert!(!cursor.take_lock_request());
    cursor.set_mode(CursorMode::Locked, true);
    assert!(
        !cursor.take_lock_request(),
        "the same mode does not retry a refused lock"
    );
    cursor.try_lock_again();
    assert_eq!(cursor.state(), CursorState::Pending);
    assert!(cursor.take_lock_request());
    cursor.lock_started();
    assert_eq!(cursor.state(), CursorState::Locked);
    cursor.set_mode(CursorMode::Hidden, true);
    assert_eq!(cursor.state(), CursorState::Hidden);
    assert!(!cursor.take_lock_request());
}

#[test]
fn the_menu_frees_a_hosted_lock_and_requests_it_again_when_closed() {
    let mut cursor = Cursor::default();
    cursor.use_window_host();
    cursor.set_mode(CursorMode::Locked, true);
    cursor.lock_started();
    cursor.set_menu_open(true);
    assert_eq!(cursor.state(), CursorState::Free);
    assert!(!cursor.take_lock_request());
    cursor.set_menu_open(false);
    assert_eq!(cursor.state(), CursorState::Pending);
    assert!(cursor.take_lock_request());
    cursor.lock_ended();
    cursor.set_menu_open(true);
    assert_eq!(cursor.state(), CursorState::Free);
    cursor.set_mode(CursorMode::Locked, false);
    assert_eq!(cursor.state(), CursorState::Pending);
    assert!(cursor.take_lock_request());
    cursor.lock_started();
    assert_eq!(cursor.state(), CursorState::Locked);
    cursor.set_menu_open(false);
    assert_eq!(cursor.state(), CursorState::Locked);
}

#[test]
fn the_world_snapshot_shows_the_mode_and_actual_state() {
    let mut app = App::new();
    app.add_plugin(InputPlugin::default());
    let cursor = app.world.get_resource_mut::<Cursor>().unwrap();
    cursor.set_mode(CursorMode::Locked, true);
    cursor.set_menu_open(true);
    let snapshot = serde_json::to_value(InputSnapshot::of(&app.world, InputPhase::Frame)).unwrap();
    assert_eq!(snapshot["cursor_mode"], "locked");
    assert_eq!(snapshot["cursor_state"], "free");
}
