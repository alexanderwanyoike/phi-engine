//! Tests that `InputPlugin` starts the input step in each fixed step of the app, and that a
//! paused frame gives its input to no fixed step.

use phi_core::{App, PauseReason, Time};
use phi_input::{GamepadBackend, InputBinding, InputMap, InputPlugin, InputState, KeyCode};

const FIXED_DT: f32 = 1.0 / 60.0;

fn app() -> App {
    let mut map = InputMap::default();
    map.bind_action("jump", vec![InputBinding::Key(KeyCode::Space)]);
    let mut app = App::new();
    app.add_plugin(InputPlugin::with_map(map));
    app.world.remove_resource::<GamepadBackend>();
    app
}

fn input(app: &mut App) -> &mut InputState {
    app.world
        .get_resource_mut::<InputState>()
        .expect("the InputPlugin adds the InputState")
}

fn set_paused(app: &mut App, paused: bool) {
    app.world.resource_or_default::<Time>().paused = paused.then_some(PauseReason::Game);
}

#[test]
fn each_fixed_step_of_the_app_is_one_input_step() {
    let mut app = app();
    app.tick(FIXED_DT);
    assert_eq!(input(&mut app).step(), 1);
    app.tick(FIXED_DT * 2.0);
    assert_eq!(input(&mut app).step(), 3);
    app.tick(FIXED_DT / 4.0);
    assert_eq!(input(&mut app).step(), 3, "a short frame has no fixed step");
}

#[test]
fn a_press_in_a_frame_with_no_fixed_step_reaches_the_next_step() {
    let mut app = app();
    input(&mut app).set_key(KeyCode::Space, true);
    app.tick(FIXED_DT / 2.0);
    input(&mut app).set_key(KeyCode::Space, false);
    app.tick(FIXED_DT);
    let jump = input(&mut app).step_action("jump");
    assert!(
        jump.pressed,
        "the step shows the press of the frame before it"
    );
    assert_eq!(jump.pressed_step, Some(1));
}

#[test]
fn a_paused_frame_runs_no_input_step_and_gives_its_input_to_no_step() {
    let mut app = app();
    app.tick(FIXED_DT);
    set_paused(&mut app, true);
    input(&mut app).set_key(KeyCode::Space, true);
    input(&mut app).set_key(KeyCode::Space, false);
    app.tick(FIXED_DT);
    app.tick(FIXED_DT);
    assert_eq!(input(&mut app).step(), 1);

    set_paused(&mut app, false);
    app.tick(FIXED_DT);
    let input = input(&mut app);
    assert_eq!(input.step(), 2);
    assert_eq!(
        input.step_action("jump").pressed_step,
        None,
        "a tap during the pause does not reach the steps"
    );
}
