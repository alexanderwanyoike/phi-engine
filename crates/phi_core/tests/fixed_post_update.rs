use phi_core::{App, PauseReason, Stage, Time};

fn app() -> App {
    let mut app = App::new();
    app.insert_resource(Time {
        fixed_dt: 0.0625,
        ..Time::default()
    });
    for stage in [Stage::FixedUpdate, Stage::FixedPostUpdate, Stage::Update] {
        app.add_system(stage, move |world| {
            world.resource_or_default::<Vec<Stage>>().push(stage);
        });
    }
    app
}

#[test]
fn fixed_stages_run_in_pairs_before_update() {
    let mut app = app();
    app.tick(0.15625);
    app.tick(0.0);

    use Stage::{FixedPostUpdate, FixedUpdate, Update};
    assert_eq!(
        app.world.get_resource::<Vec<Stage>>().unwrap(),
        &[
            FixedUpdate,
            FixedPostUpdate,
            FixedUpdate,
            FixedPostUpdate,
            Update,
            Update
        ]
    );
}

#[test]
fn pausing_in_a_fixed_step_lets_that_step_finish() {
    let mut app = app();
    app.add_system(Stage::FixedUpdate, |world| {
        world.resource_or_default::<Time>().paused = Some(PauseReason::Game);
    });
    app.tick(0.15625);

    use Stage::{FixedPostUpdate, FixedUpdate, Update};
    assert_eq!(
        app.world.get_resource::<Vec<Stage>>().unwrap(),
        &[FixedUpdate, FixedPostUpdate, Update]
    );
    let time = app.world.get_resource::<Time>().unwrap();
    assert_eq!(time.fixed_fraction(), 1.0);
}

#[test]
fn a_slow_frame_keeps_the_fixed_fraction_at_one() {
    let mut app = App::new();
    app.tick(0.25);

    let time = app.world.get_resource::<Time>().unwrap();
    assert!(time.accumulator > time.fixed_dt);
    assert_eq!(time.fixed_fraction(), 1.0);
}

#[test]
fn the_fixed_fraction_is_the_time_left_divided_by_the_step_time() {
    let mut app = app();
    app.tick(0.15625);
    let time = app.world.get_resource::<Time>().unwrap();
    assert_eq!(time.fixed_fraction(), 0.5);
}
