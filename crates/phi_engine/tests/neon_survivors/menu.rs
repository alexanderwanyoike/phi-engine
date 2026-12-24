//! The pause menu of Neon Survivors, with a slider for each bus and for the vibration.

use std::path::Path;

use phi_audio::{
    apply_audio_command, AudioCommand, AudioMixer, BusName, FadeSeconds, SetBusArgs, Volume,
};
use phi_core::{App, PauseReason, Time};
use phi_engine::storage::Storage;
use phi_engine::ui::{ElementProps, UiFocus, UiTree};
use phi_input::{InputState, KeyCode, Vibration, VibrationStatus, VibrationStrength};

use crate::{run_for, start_after_loads, start_with_files_in, FRAME};

/// The volume of the music track while the pause menu is open.
const PAUSED_MUSIC: f32 = 0.3;
/// The time of the fades of the pause menu.
const PAUSE_FADE: f32 = 0.4;
/// The fade-in of the music is 2 s, with a margin of 0.1 s so that the fade is complete.
const FADE_IN: f32 = 2.1;

/// Holds the key for one frame, and then releases it for one frame.
fn tap_key(app: &mut App, key: KeyCode) {
    for down in [true, false] {
        app.world
            .get_resource_mut::<InputState>()
            .unwrap()
            .set_key(key, down);
        app.step_frames(1, FRAME);
    }
}

fn pause_reason(app: &App) -> Option<PauseReason> {
    app.world.get_resource::<Time>().unwrap().paused
}

fn bus(app: &App, name: &str) -> f32 {
    let mixer = app.world.get_resource::<AudioMixer>().unwrap();
    mixer.bus_volume(&BusName::new(name).unwrap()).unwrap()
}

/// The volume of the one music track, with no bus and no master volume.
fn track(app: &App) -> f32 {
    let mixer = app.world.get_resource::<AudioMixer>().unwrap();
    let music = BusName::new("music").unwrap();
    let tracks: Vec<f32> = mixer
        .sounds()
        .filter(|sound| sound.bus == Some(&music))
        .map(|sound| sound.volume)
        .collect();
    match tracks.as_slice() {
        [volume] => *volume,
        _ => panic!("not one music track: {tracks:?}"),
    }
}

/// Sets the bus as a tool or the settings of the player do.
fn set_bus(app: &mut App, name: &str, volume: f32) {
    let command = AudioCommand::SetBus(SetBusArgs {
        bus: BusName::new(name).unwrap(),
        volume: Some(Volume::new(volume).unwrap()),
        muted: None,
        seconds: FadeSeconds::ZERO,
    });
    apply_audio_command(&mut app.world, command).unwrap();
}

/// The label and the value of the slider that has the focus.
fn focused_slider(app: &App) -> (String, f32) {
    let tree = app.world.get_resource::<UiTree>().unwrap();
    let focused = app
        .world
        .get_resource::<UiFocus>()
        .unwrap()
        .focused()
        .expect("an element has the focus");
    let ElementProps::Slider(slider) = &tree.get(focused).unwrap().props else {
        panic!(
            "the focus is not on a slider: {:?}",
            tree.get(focused).unwrap().props
        );
    };
    let label = tree
        .children(focused)
        .iter()
        .find_map(|&child| match &tree.get(child).unwrap().props {
            ElementProps::Text(text) => Some(text.content.clone()),
            _ => None,
        })
        .unwrap_or_default();
    (label, slider.value)
}

fn assert_near(actual: f32, expected: f32, at: &str) {
    assert!(
        (actual - expected).abs() < 1e-4,
        "{at}: {actual} is not {expected}"
    );
}

#[test]
fn the_pause_menu_has_a_slider_for_each_bus_and_the_sliders_change_the_bus_volumes() {
    let mut app = start_after_loads();
    tap_key(&mut app, KeyCode::Escape);
    assert_eq!(pause_reason(&app), Some(PauseReason::Game));
    assert_eq!(focused_slider(&app), ("Music".to_owned(), 100.0));

    tap_key(&mut app, KeyCode::Left);
    tap_key(&mut app, KeyCode::Left);
    assert_near(bus(&app, "music"), 0.8, "music");

    tap_key(&mut app, KeyCode::Down);
    assert_eq!(focused_slider(&app).0, "Effects");
    for _ in 0..3 {
        tap_key(&mut app, KeyCode::Left);
    }
    assert_near(bus(&app, "effects"), 0.7, "effects");
    assert_near(bus(&app, "music"), 0.8, "music after effects");

    tap_key(&mut app, KeyCode::Escape);
    app.step_frames(1, FRAME);
    assert_eq!(pause_reason(&app), None, "Escape resumes the game");
}

#[test]
fn the_sliders_show_a_bus_volume_that_a_tool_set_while_the_menu_was_closed() {
    let mut app = start_after_loads();
    set_bus(&mut app, "music", 0.5);
    app.step_frames(1, FRAME);

    tap_key(&mut app, KeyCode::Escape);
    assert_eq!(focused_slider(&app), ("Music".to_owned(), 50.0));
    tap_key(&mut app, KeyCode::Left);
    assert_near(bus(&app, "music"), 0.4, "music");
}

#[test]
fn a_pause_fades_the_music_track_to_0_3_a_close_fades_it_back_and_the_bus_keeps_its_volume() {
    let mut app = start_after_loads();
    set_bus(&mut app, "music", 0.2);
    run_for(&mut app, FADE_IN);
    assert_near(track(&app), 1.0, "after the fade-in");

    tap_key(&mut app, KeyCode::Escape);
    run_for(&mut app, PAUSE_FADE);
    assert_eq!(pause_reason(&app), Some(PauseReason::Game));
    assert_near(track(&app), PAUSED_MUSIC, "in the pause");
    assert_near(bus(&app, "music"), 0.2, "the bus in the pause");

    tap_key(&mut app, KeyCode::Escape);
    run_for(&mut app, PAUSE_FADE);
    assert_eq!(pause_reason(&app), None);
    assert_near(track(&app), 1.0, "after the pause");
    assert_near(bus(&app, "music"), 0.2, "the bus after the pause");
}

#[test]
fn two_quick_opens_and_closes_of_the_pause_menu_end_the_track_at_1() {
    let mut app = start_after_loads();
    run_for(&mut app, FADE_IN);

    // Each tap takes two frames, so each action comes a few frames into the fade before it.
    for round in 0..2 {
        tap_key(&mut app, KeyCode::Escape);
        assert_eq!(pause_reason(&app), Some(PauseReason::Game), "open {round}");
        tap_key(&mut app, KeyCode::Escape);
        app.step_frames(1, FRAME);
        assert_eq!(pause_reason(&app), None, "close {round}");
        let fading = track(&app);
        assert!(
            fading > PAUSED_MUSIC && fading < 1.0,
            "close {round}: {fading} is not in a fade"
        );
    }
    run_for(&mut app, PAUSE_FADE);
    assert_near(track(&app), 1.0, "after the fades");
}

/// Closes the menu, waits for the files of the settings, and starts the game again.
fn close_and_restart(mut app: App, folder: &Path) -> App {
    tap_key(&mut app, KeyCode::Escape);
    app.world.get_resource_mut::<Storage>().unwrap().finish();
    drop(app);
    start_with_files_in(folder)
}

#[test]
fn a_bus_volume_of_the_menu_stays_after_a_restart() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = start_with_files_in(folder.path());
    tap_key(&mut app, KeyCode::Escape);
    tap_key(&mut app, KeyCode::Left);
    tap_key(&mut app, KeyCode::Left);
    assert_near(bus(&app, "music"), 0.8, "music");

    let next = close_and_restart(app, folder.path());
    assert_near(bus(&next, "music"), 0.8, "music after a restart");
}

fn vibration(app: &App) -> &Vibration {
    app.world.get_resource::<Vibration>().unwrap()
}

fn vibration_mut(app: &mut App) -> &mut Vibration {
    app.world.get_resource_mut::<Vibration>().unwrap()
}

/// Opens the pause menu and moves the focus to the third slider.
fn open_the_vibration_slider(app: &mut App) -> (String, f32) {
    tap_key(app, KeyCode::Escape);
    tap_key(app, KeyCode::Down);
    tap_key(app, KeyCode::Down);
    focused_slider(app)
}

#[test]
fn the_vibration_slider_sets_the_strength_and_plays_one_short_pulse() {
    let mut app = start_after_loads();
    assert_eq!(
        open_the_vibration_slider(&mut app),
        ("Vibration".to_owned(), 100.0)
    );

    tap_key(&mut app, KeyCode::Left);

    assert_near(vibration(&app).strength().get(), 0.9, "the strength");
    let pulses: Vec<_> = vibration(&app)
        .log()
        .iter()
        .map(|pulse| (pulse.low, pulse.high, pulse.seconds))
        .collect();
    assert_eq!(pulses, [(0.6, 0.6, 0.15)]);
}

#[test]
fn a_drag_of_the_vibration_slider_leaves_one_live_pulse() {
    let mut app = start_after_loads();
    // A pad with no device: the test reads the levels, and no motor moves.
    vibration_mut(&mut app).set_pad(VibrationStatus::Ready);
    open_the_vibration_slider(&mut app);

    // Each step comes before the pulse of the step before it ends.
    for _ in 0..5 {
        tap_key(&mut app, KeyCode::Left);
    }

    let motors = vibration(&app).motors();
    assert_near(motors.low(), 0.6 * 0.5, "one pulse at the strength 0.5");
    assert_eq!(vibration(&app).log().iter().count(), 5);
}

#[test]
fn the_vibration_slider_shows_a_strength_that_a_tool_set_while_the_menu_was_closed() {
    let mut app = start_after_loads();
    vibration_mut(&mut app).set_strength(VibrationStrength::new(0.5).unwrap());
    app.step_frames(1, FRAME);

    assert_eq!(
        open_the_vibration_slider(&mut app),
        ("Vibration".to_owned(), 50.0)
    );
}

#[test]
fn the_vibration_strength_of_the_menu_stays_after_a_restart() {
    let folder = tempfile::tempdir().unwrap();
    let mut app = start_with_files_in(folder.path());
    open_the_vibration_slider(&mut app);
    tap_key(&mut app, KeyCode::Left);
    let next = close_and_restart(app, folder.path());
    assert_near(vibration(&next).strength().get(), 0.9, "after a restart");
}
