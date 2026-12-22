//! The pause menu of Neon Survivors, with a slider for each bus.

use phi_audio::{
    apply_audio_command, AudioCommand, AudioMixer, BusName, FadeSeconds, SetBusArgs, Volume,
};
use phi_core::{App, PauseReason, Time};
use phi_engine::asset::step_frames_after_held_loads;
use phi_engine::ui::{ElementProps, UiFocus, UiTree};
use phi_input::{InputState, KeyCode};

use crate::{start, FRAME};

/// Starts the game and waits until its files are ready, so the game time runs.
fn started() -> App {
    let mut app = start();
    // The player preloads an effect in its first frame, and the game time stands still until
    // the file is ready, so the second frame waits for it.
    step_frames_after_held_loads(&mut app, 2, FRAME).unwrap();
    assert_eq!(pause_reason(&app), None, "the game runs after its loads");
    app
}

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
    let mut app = started();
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
    let mut app = started();
    set_bus(&mut app, "music", 0.5);
    app.step_frames(1, FRAME);

    tap_key(&mut app, KeyCode::Escape);
    assert_eq!(focused_slider(&app), ("Music".to_owned(), 50.0));
    tap_key(&mut app, KeyCode::Left);
    assert_near(bus(&app, "music"), 0.4, "music");
}
