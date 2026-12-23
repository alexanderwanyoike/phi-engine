//! The display of a game on a page. The tests give the fullscreen state of the browser.

use std::time::Duration;

use phi_render::{
    Confirm, DisplayChange, DisplayControl, DisplayPatch, DisplaySettings, DisplaySupport,
    RevertReason, WindowMode,
};

const FULLSCREEN: WindowMode = WindowMode::Fullscreen;
const WINDOWED: WindowMode = WindowMode::Windowed;

fn page_with(saved: WindowMode, window_modes: &[WindowMode]) -> DisplayControl {
    let mut control = DisplayControl::new(DisplaySettings {
        window_mode: saved,
        ..DisplaySettings::default()
    });
    control.use_page_host(DisplaySupport {
        window_modes: window_modes.to_vec(),
        modes: false,
        sizes: false,
        monitors: false,
        vsync: false,
        frame_limit: false,
    });
    control
}

fn page(saved: WindowMode) -> DisplayControl {
    page_with(saved, &[WINDOWED, FULLSCREEN])
}

fn apply(control: &mut DisplayControl, window_mode: WindowMode) {
    let patch = DisplayPatch {
        window_mode: Some(window_mode),
        ..DisplayPatch::default()
    };
    control.apply(&patch, Confirm::default()).unwrap();
}

fn waiting(seconds_left: f32) -> DisplayChange {
    DisplayChange::Waiting { seconds_left }
}

fn reverted(reason: RevertReason) -> DisplayChange {
    DisplayChange::Reverted { reason }
}

/// The window modes of the current and of the kept values.
fn modes(control: &DisplayControl) -> (WindowMode, WindowMode) {
    let current = control.current().settings.window_mode;
    (current, control.kept().settings.window_mode)
}

#[test]
fn a_request_waits_for_the_browser_and_then_the_time_starts_again() {
    let mut control = page(WINDOWED);

    apply(&mut control, FULLSCREEN);
    control.advance(Duration::from_secs(10));
    assert!(control.wants_page_fullscreen());
    assert_eq!(modes(&control), (WINDOWED, WINDOWED));
    assert_eq!(control.change(), waiting(5.0));

    control.follow_page(true);
    assert_eq!(modes(&control), (FULLSCREEN, WINDOWED));
    assert_eq!(control.change(), waiting(15.0));

    control.confirm();
    assert_eq!(modes(&control), (FULLSCREEN, FULLSCREEN));
    assert_eq!(control.change(), DisplayChange::Kept);
}

#[test]
fn the_end_of_the_time_ends_a_request_and_a_fullscreen_page() {
    for starts in [false, true] {
        let mut control = page(WINDOWED);
        apply(&mut control, FULLSCREEN);
        assert!(control.wants_page_fullscreen());
        control.follow_page(starts);

        control.advance(Duration::from_secs(15));

        assert!(!control.wants_page_fullscreen());
        assert_eq!(control.change(), reverted(RevertReason::Timeout));
        control.follow_page(false);
        assert_eq!(modes(&control), (WINDOWED, WINDOWED));
        assert_eq!(control.change(), reverted(RevertReason::Timeout));
    }
}

#[test]
fn a_player_who_leaves_fullscreen_in_the_wait_reverts_the_change() {
    let mut control = page(WINDOWED);
    apply(&mut control, FULLSCREEN);
    control.follow_page(true);

    control.follow_page(false);

    assert_eq!(control.change(), reverted(RevertReason::Player));
    assert_eq!(modes(&control), (WINDOWED, WINDOWED));
    assert!(!control.wants_page_fullscreen());
}

#[test]
fn a_player_who_leaves_kept_fullscreen_keeps_the_page() {
    let mut control = page(WINDOWED);
    apply(&mut control, FULLSCREEN);
    control.follow_page(true);
    control.confirm();

    control.follow_page(false);

    assert_eq!(modes(&control), (WINDOWED, WINDOWED));
    assert!(!control.wants_page_fullscreen());
}

#[test]
fn a_player_who_leaves_fullscreen_in_the_wait_stays_in_the_page_with_kept_fullscreen() {
    let mut control = page(FULLSCREEN);
    control.follow_page(true);
    apply(&mut control, WINDOWED);
    apply(&mut control, FULLSCREEN);

    control.follow_page(false);

    assert_eq!(control.change(), reverted(RevertReason::Player));
    assert_eq!(modes(&control), (WINDOWED, WINDOWED));
    assert!(!control.wants_page_fullscreen());
}

#[test]
fn saved_fullscreen_waits_for_the_browser_with_no_confirm() {
    let mut control = page(FULLSCREEN);
    assert!(control.wants_page_fullscreen());
    assert_eq!(modes(&control), (WINDOWED, FULLSCREEN));

    control.follow_page(true);

    assert_eq!(modes(&control), (FULLSCREEN, FULLSCREEN));
    assert_eq!(control.change(), DisplayChange::None);
}

/// The player sees no change, so there is nothing to confirm.
#[test]
fn a_change_while_saved_fullscreen_waits_needs_no_confirm() {
    for (window_mode, wants) in [(FULLSCREEN, true), (WINDOWED, false)] {
        let mut control = page(FULLSCREEN);

        apply(&mut control, window_mode);

        assert_eq!(control.change(), DisplayChange::None);
        assert_eq!(control.wants_page_fullscreen(), wants);
        assert_eq!(modes(&control), (WINDOWED, window_mode));
    }
}

#[test]
fn a_change_to_the_page_can_go_back_to_fullscreen() {
    let mut control = page(FULLSCREEN);
    control.follow_page(true);

    apply(&mut control, WINDOWED);
    assert!(!control.wants_page_fullscreen());
    control.follow_page(false);
    assert_eq!(control.change(), waiting(15.0));

    control.revert();
    assert!(control.wants_page_fullscreen());
    assert_eq!(modes(&control), (WINDOWED, FULLSCREEN));
}

#[test]
fn a_refused_request_ends_and_the_player_can_ask_again() {
    for saved in [WINDOWED, FULLSCREEN] {
        let mut control = page(saved);
        if saved == WINDOWED {
            apply(&mut control, FULLSCREEN);
        }

        control.mode_refused();
        assert_eq!(control.change(), reverted(RevertReason::Refused));
        assert_eq!(modes(&control), (WINDOWED, saved));
        assert!(!control.wants_page_fullscreen());

        apply(&mut control, FULLSCREEN);
        assert_eq!(control.change(), waiting(15.0));
        assert!(control.wants_page_fullscreen());
    }
}

#[test]
fn a_page_that_cannot_be_fullscreen_stays_a_page_and_keeps_the_saved_mode() {
    let control = page_with(FULLSCREEN, &[WINDOWED]);

    assert_eq!(modes(&control), (WINDOWED, FULLSCREEN));
    assert!(!control.wants_page_fullscreen());
}
