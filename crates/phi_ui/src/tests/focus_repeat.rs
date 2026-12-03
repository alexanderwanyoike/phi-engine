use phi_core::App;
use phi_input::{GamepadAxis, KeyCode};

use super::focus_support::{app_with, focused, input, menu, set_pad};

const STEP: f32 = 0.01;

/// The number of moves after the direction was held for this time, in steps of 0.01 s.
fn moves_after(held: f32, hold: impl Fn(&mut App)) -> u32 {
    let mut app = app_with(menu(false, 6));
    let mut time = 0.0;
    loop {
        hold(&mut app);
        app.tick(STEP);
        if time >= held {
            break;
        }
        time += STEP;
    }
    focused(&app).map_or(0, |id| (id - 3) / 2 + 1)
}

fn key_down(app: &mut App) {
    input(app).set_key(KeyCode::Down, true);
}

fn stick_down(app: &mut App) {
    set_pad(app, &[], &[(GamepadAxis::LeftStickY, -1.0)]);
}

#[test]
fn a_held_key_repeats_after_0_4_s_and_then_each_0_12_s() {
    assert_eq!(moves_after(0.0, key_down), 1, "the press moves at once");
    assert_eq!(moves_after(0.38, key_down), 1);
    assert_eq!(moves_after(0.42, key_down), 2);
    assert_eq!(moves_after(0.5, key_down), 2);
    assert_eq!(moves_after(0.54, key_down), 3);
    assert_eq!(moves_after(0.66, key_down), 4);
}

#[test]
fn a_held_stick_repeats_as_a_held_key() {
    assert_eq!(moves_after(0.38, stick_down), 1);
    assert_eq!(moves_after(0.42, stick_down), 2);
    assert_eq!(moves_after(0.54, stick_down), 3);
}

#[test]
fn a_release_starts_the_repeat_time_again() {
    let mut app = app_with(menu(false, 6));
    for _ in 0..30 {
        key_down(&mut app);
        app.tick(STEP);
    }
    input(&mut app).set_key(KeyCode::Down, false);
    app.tick(STEP);
    for _ in 0..30 {
        key_down(&mut app);
        app.tick(STEP);
    }
    assert_eq!(focused(&app), Some(5), "two presses and no repeat");
}
