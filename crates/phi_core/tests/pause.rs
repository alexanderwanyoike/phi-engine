//! Tests how a pause changes the schedule of `App::tick`.

use std::ops::Range;

use phi_core::{App, PauseReason, Stage, Time};

/// The input of one frame, which the fixed updates read.
#[derive(Default)]
struct Steer(f32);

/// A body that the fixed updates move with the input.
#[derive(Default, Debug, Clone, Copy, PartialEq)]
struct Body {
    position: f32,
    velocity: f32,
    fixed_steps: u32,
}

fn app() -> App {
    let mut app = App::new();
    app.insert_resource(Steer::default())
        .insert_resource(Body::default());
    app.add_system(Stage::FixedUpdate, |world| {
        let dt = world.get_resource::<Time>().unwrap().fixed_dt;
        let steer = world.get_resource::<Steer>().unwrap().0;
        let body = world.get_resource_mut::<Body>().unwrap();
        body.velocity += steer * dt;
        body.position += body.velocity * dt;
        body.fixed_steps += 1;
    });
    app
}

/// Frame times that do not divide into fixed steps, so the fixed updates keep time from one
/// frame to the next.
fn frame_time(frame: usize) -> f32 {
    [1.0 / 50.0, 1.0 / 75.0, 1.0 / 144.0, 1.0 / 30.0][frame % 4]
}

fn steer(frame: usize) -> f32 {
    ((frame * 7) % 11) as f32 - 5.0
}

/// Plays the frames with the input that each frame gives.
fn play(app: &mut App, frames: Range<usize>) {
    for frame in frames {
        app.world.get_resource_mut::<Steer>().unwrap().0 = steer(frame);
        app.tick(frame_time(frame));
    }
}

fn set_paused(app: &mut App, paused: Option<PauseReason>) {
    app.world.get_resource_mut::<Time>().unwrap().paused = paused;
}

fn body(app: &App) -> Body {
    *app.world.get_resource::<Body>().unwrap()
}

#[test]
fn the_same_input_with_and_without_a_pause_gives_the_same_fixed_update_results() {
    let mut unpaused = app();
    play(&mut unpaused, 0..120);

    let mut paused = app();
    play(&mut paused, 0..50);
    set_paused(&mut paused, Some(PauseReason::Game));
    for frame in 0..40 {
        // The input during the pause must not reach the fixed updates.
        paused.world.get_resource_mut::<Steer>().unwrap().0 = 9.0;
        paused.tick(frame_time(frame));
    }
    set_paused(&mut paused, None);
    play(&mut paused, 50..120);

    assert_eq!(body(&paused), body(&unpaused));
}

/// The number of times that each stage ran.
#[derive(Default, Debug, PartialEq)]
struct StageRuns {
    pre_update: u32,
    update: u32,
    post_update: u32,
    render: u32,
}

fn count_stage_runs(app: &mut App) {
    app.insert_resource(StageRuns::default());
    let count = |stage: fn(&mut StageRuns) -> &mut u32| {
        move |world: &mut phi_core::World| *stage(world.get_resource_mut().unwrap()) += 1
    };
    app.add_system(Stage::PreUpdate, count(|runs| &mut runs.pre_update))
        .add_system(Stage::Update, count(|runs| &mut runs.update))
        .add_system(Stage::PostUpdate, count(|runs| &mut runs.post_update))
        .add_system(Stage::Render, count(|runs| &mut runs.render));
}

#[test]
fn a_paused_game_runs_no_fixed_updates_and_keeps_its_time_but_runs_the_other_stages() {
    let mut app = app();
    count_stage_runs(&mut app);
    // A long frame leaves fixed update time that the next frames use.
    app.tick(0.25);
    let before = *app.world.get_resource::<Time>().unwrap();
    let fixed_steps = body(&app).fixed_steps;
    app.insert_resource(StageRuns::default());

    set_paused(&mut app, Some(PauseReason::Game));
    app.step_frames(30, 1.0 / 60.0);

    assert_eq!(body(&app).fixed_steps, fixed_steps);
    let time = *app.world.get_resource::<Time>().unwrap();
    assert_eq!(time.elapsed, before.elapsed);
    assert_eq!(time.accumulator, before.accumulator);
    assert_eq!(time.frame, before.frame + 30);
    assert_eq!(
        time.delta,
        1.0 / 60.0,
        "the other stages get the frame time"
    );
    let runs = app.world.get_resource::<StageRuns>().unwrap();
    assert_eq!(
        *runs,
        StageRuns {
            pre_update: 30,
            update: 30,
            post_update: 30,
            render: 30,
        }
    );
}

/// Makes the first fixed step pause the game, as a game over does.
#[derive(Default)]
struct PauseOnce(bool);

#[test]
fn a_pause_during_the_fixed_updates_stops_the_other_steps_of_the_frame() {
    let mut app = app();
    app.insert_resource(PauseOnce::default());
    app.add_system(Stage::FixedUpdate, |world| {
        let has_paused = world.get_resource_mut::<PauseOnce>().unwrap();
        if !has_paused.0 {
            has_paused.0 = true;
            world.get_resource_mut::<Time>().unwrap().paused = Some(PauseReason::Game);
        }
    });

    // The frame has time for 3.5 fixed steps.
    app.tick(3.5 / 60.0);
    assert_eq!(body(&app).fixed_steps, 1);

    set_paused(&mut app, None);
    app.tick(0.0);
    assert_eq!(
        body(&app).fixed_steps,
        3,
        "the steps that did not run stay for the frames after the pause"
    );
}

#[test]
fn a_game_pause_that_starts_in_preupdate_keeps_the_time_of_that_frame() {
    let mut app = app();
    app.add_system(Stage::PreUpdate, |world| {
        world.resource_or_default::<Time>().paused = Some(PauseReason::Game);
    });
    let step = 1.0 / 60.0;
    app.tick(step);
    let time = app.world.get_resource::<Time>().unwrap();
    assert_eq!(time.elapsed, f64::from(step));
    assert_eq!(time.accumulator, step);
    assert_eq!(body(&app).fixed_steps, 0);
}
