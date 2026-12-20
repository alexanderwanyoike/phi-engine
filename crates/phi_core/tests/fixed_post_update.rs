use phi_core::{App, PauseReason, Stage, Time};

fn app() -> App {
    let mut app = App::new();
    app.insert_resource(Time {
        fixed_dt: 0.0625,
        ..Time::default()
    });
    for stage in [
        Stage::FixedUpdate,
        Stage::FixedPostUpdate,
        Stage::FixedLast,
        Stage::Update,
    ] {
        app.add_system(stage, move |world| {
            world.resource_or_default::<Vec<Stage>>().push(stage);
        });
    }
    app
}

#[test]
fn fixed_stages_run_in_order_before_update() {
    let mut app = app();
    app.tick(0.15625);
    app.tick(0.0);

    use Stage::{FixedLast, FixedPostUpdate, FixedUpdate, Update};
    assert_eq!(
        app.world.get_resource::<Vec<Stage>>().unwrap(),
        &[
            FixedUpdate,
            FixedPostUpdate,
            FixedLast,
            FixedUpdate,
            FixedPostUpdate,
            FixedLast,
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

    use Stage::{FixedLast, FixedPostUpdate, FixedUpdate, Update};
    assert_eq!(
        app.world.get_resource::<Vec<Stage>>().unwrap(),
        &[FixedUpdate, FixedPostUpdate, FixedLast, Update]
    );
    let time = app.world.get_resource::<Time>().unwrap();
    assert_eq!(time.fixed_fraction(), 1.0);
}

#[test]
fn slow_frames_do_not_leave_a_backlog_for_later_frames() {
    let mut app = App::new();
    app.add_system(Stage::FixedUpdate, |world| {
        *world.resource_or_default::<usize>() += 1;
    });
    for frame in 1..=10 {
        app.tick(0.25);
        assert_eq!(*app.world.get_resource::<usize>().unwrap(), frame * 8);
        let time = app.world.get_resource::<Time>().unwrap();
        assert!(time.accumulator >= 0.0 && time.accumulator < time.fixed_dt);
        assert!((0.0..1.0).contains(&time.fixed_fraction()));
    }
    for frame in 1..=10 {
        app.tick(1.0 / 60.0);
        assert_eq!(*app.world.get_resource::<usize>().unwrap(), 80 + frame);
    }
}

#[test]
fn a_slow_frame_keeps_its_fractional_step() {
    let mut app = App::new();
    app.insert_resource(Time {
        fixed_dt: 0.015625,
        ..Time::default()
    });
    app.tick(0.1953125);
    let time = app.world.get_resource::<Time>().unwrap();
    assert_eq!(time.fixed_fraction(), 0.5);
}

#[test]
fn the_fixed_fraction_is_the_time_left_divided_by_the_step_time() {
    let mut app = app();
    app.tick(0.15625);
    let time = app.world.get_resource::<Time>().unwrap();
    assert_eq!(time.fixed_fraction(), 0.5);
}
