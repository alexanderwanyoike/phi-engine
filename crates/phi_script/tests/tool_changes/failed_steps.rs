//! Tool changes that go back after a failed step. A tick of no time runs only the update phase,
//! so it is one script step.

use phi_core::{Quat, Transform3D, Vec3};
use phi_scene::{BodyPose2D, BodyPose3D, BodyPoses2D, BodyPoses3D, Hidden};

use super::*;

/// These fail the step in a hook, in the comparison of the flush, and in Rust after the scripts
/// ended the step.
pub(super) const BREAKERS: [&str; 3] = [
    "ThrowOnSignal",
    "BreakComparisonOnSignal",
    "SendTextOnSignal",
];

/// The scripts read the target in each step, and each breaker can fail one step.
struct Game {
    app: App,
    target: Entity,
    reporter: Entity,
    breakers: [Entity; 3],
}

impl Game {
    fn start() -> Self {
        let mut app = start();
        let target = app.world.spawn();
        let breakers = BREAKERS.map(|component| {
            let breaker = add_scripted(&mut app, component);
            app.world.insert_component(breaker, Sprite2D::default());
            breaker
        });
        let reporter = add_scripted(&mut app, "TargetValuesReporter");
        let mut game = Self {
            app,
            target,
            reporter,
            breakers,
        };
        game.fill_target();
        game.good_step();
        assert_eq!(last_error(&game.app), None);
        game
    }

    fn fill_target(&mut self) {
        let world = &mut self.app.world;
        world.insert_component(self.target, Tag("target".to_owned()));
        world.insert_component(self.target, Transform2D::default());
        world.insert_component(self.target, light());
    }

    fn good_step(&mut self) {
        self.app.tick(0.0);
    }

    fn failed_step(&mut self, breaker: usize) {
        let error = last_error(&self.app).map(str::to_owned);
        transform(&mut self.app, self.breakers[breaker]).z = 1.0;
        self.app.tick(0.0);
        assert_ne!(
            last_error(&self.app),
            error.as_deref(),
            "the step of {} did not fail",
            BREAKERS[breaker]
        );
    }

    /// What a script read of the target in the last good step.
    fn reported(&self) -> Transform2D {
        *self
            .app
            .world
            .get_component::<Transform2D>(self.reporter)
            .unwrap()
    }

    fn hide(&mut self) {
        self.app.world.insert_component(self.target, Hidden);
    }

    fn show(&mut self) {
        self.app.world.remove_component::<Hidden>(self.target);
    }

    fn add_body(&mut self) {
        let body = Body {
            kind: BodyKind::Dynamic,
            ..Body::default()
        };
        self.app.world.insert_component(self.target, body);
        self.app
            .world
            .insert_component(self.target, Collider2D::default());
    }
}

#[test]
fn a_tool_change_that_goes_back_after_a_failed_step_reaches_the_scripts() {
    for (breaker, name) in BREAKERS.into_iter().enumerate() {
        let mut game = Game::start();
        game.hide();
        set_x(&mut game.app, game.target, 3.0);
        game.app.world.remove_component::<PointLight>(game.target);
        game.failed_step(breaker);

        game.show();
        set_x(&mut game.app, game.target, 0.0);
        game.app.world.insert_component(game.target, light());
        game.good_step();

        let seen = game.reported();
        assert_eq!(
            (seen.position.x, seen.position.y, seen.z),
            (0.0, 1.0, 1.0),
            "{name}"
        );
    }
}

#[test]
fn a_tool_change_that_goes_back_after_two_failed_steps_reaches_the_scripts() {
    let mut game = Game::start();
    game.hide();
    game.failed_step(0);
    game.failed_step(2);

    game.show();
    game.good_step();

    assert_eq!(game.reported().position.y, 1.0);
}

/// Replaces the target with a new entity, which the scripts first get in a step that fails.
fn game_with_a_new_target(breaker: usize) -> Game {
    let mut game = Game::start();
    game.app.world.despawn(game.target);
    game.good_step();
    game.target = game.app.world.spawn();
    game.fill_target();
    game.failed_step(breaker);
    game
}

#[test]
fn a_tool_change_to_an_entity_whose_first_step_failed_reaches_the_scripts() {
    for (breaker, name) in BREAKERS.into_iter().enumerate() {
        let mut game = game_with_a_new_target(breaker);
        game.hide();
        set_x(&mut game.app, game.target, 3.0);
        game.good_step();

        let seen = game.reported();
        assert_eq!((seen.position.x, seen.position.y), (3.0, -1.0), "{name}");
    }
}

#[test]
fn a_tool_change_to_a_new_entity_that_goes_back_after_a_failed_step_reaches_the_scripts() {
    let mut game = game_with_a_new_target(0);
    game.hide();
    game.failed_step(2);

    game.show();
    game.good_step();

    assert_eq!(game.reported().position.y, 1.0);
}

#[test]
fn a_script_change_from_a_failed_step_stays_when_the_tool_change_goes_back() {
    let mut game = Game::start();
    let [breaker, ..] = game.breakers;
    set_x(&mut game.app, breaker, 3.0);
    game.failed_step(0);

    set_x(&mut game.app, breaker, 0.0);
    game.good_step();

    assert_eq!(x(&game.app, breaker), 5.0);
}

#[test]
fn a_script_change_to_a_new_entity_from_a_failed_step_stays() {
    let mut app = start();
    app.tick(0.0);
    let entity = add_scripted(&mut app, "ThrowOnSignal");
    transform(&mut app, entity).z = 1.0;
    app.tick(0.0);
    assert!(last_error(&app).is_some(), "the step did not fail");

    set_x(&mut app, entity, 3.0);
    app.tick(0.0);

    assert_eq!(x(&app, entity), 5.0);
}

#[test]
fn an_entity_that_a_tool_removes_after_a_failed_step_leaves_the_scripts() {
    let mut game = game_with_a_new_target(0);
    game.hide();
    game.failed_step(1);
    game.app.world.despawn(game.target);
    game.good_step();

    game.target = game.app.world.spawn();
    game.fill_target();
    set_x(&mut game.app, game.target, 4.0);
    game.good_step();

    assert_eq!(game.reported().position, Vec2::new(4.0, 1.0));
}

fn game_with_a_body() -> Game {
    let mut game = Game::start();
    game.add_body();
    pose_target(&mut game, 0.0, 0.0);
    game.good_step();
    game
}

/// Moves the body as a physics step does.
fn pose_target(game: &mut Game, x: f32, velocity: f32) {
    set_x(&mut game.app, game.target, x);
    game.app.world.insert_resource(BodyPoses2D(vec![BodyPose2D {
        entity: game.target,
        position: Vec2::new(x, 0.0),
        rotation: 0.0,
        linear_velocity: Vec2::new(0.0, velocity),
        angular_velocity: 0.0,
    }]));
}

#[test]
fn a_body_pose_that_goes_back_after_a_failed_step_reaches_the_scripts() {
    let mut game = game_with_a_body();
    pose_target(&mut game, 3.0, -2.0);
    game.failed_step(0);

    pose_target(&mut game, 0.0, 0.0);
    game.good_step();

    let seen = game.reported();
    assert_eq!((seen.position.x, seen.rotation), (0.0, 0.0));
}

#[test]
fn a_tool_that_moves_a_body_back_after_a_failed_step_reaches_the_scripts() {
    let mut game = game_with_a_body();
    pose_target(&mut game, 3.0, -2.0);
    game.failed_step(0);

    set_x(&mut game.app, game.target, 0.0);
    game.good_step();

    assert_eq!(game.reported().position.x, 0.0);
}

#[test]
fn a_3d_body_that_goes_back_after_a_failed_step_reaches_the_scripts() {
    for by_a_tool in [false, true] {
        let mut game = Game::start();
        let reporter = add_scripted(&mut game.app, "Body3dReporter");
        let body = game.app.world.spawn();
        let world = &mut game.app.world;
        world.insert_component(body, Tag("body 3d".to_owned()));
        world.insert_component(body, Collider3D::default());
        world.insert_component(
            body,
            Body {
                kind: BodyKind::Dynamic,
                ..Body::default()
            },
        );
        pose_3d(&mut game, body, 0.0, 0.0);
        game.good_step();
        pose_3d(&mut game, body, 3.0, -2.0);
        game.failed_step(0);

        if by_a_tool {
            // Physics did not run, so its last pose is not the pose of the body.
            place_3d(&mut game, body, 0.0);
        } else {
            pose_3d(&mut game, body, 0.0, 0.0);
        }
        game.good_step();

        assert_eq!(x(&game.app, reporter), 0.0, "by a tool: {by_a_tool}");
        if !by_a_tool {
            assert_eq!(transform(&mut game.app, reporter).position.y, 0.0);
        }
    }
}

fn place_3d(game: &mut Game, body: Entity, x: f32) {
    game.app
        .world
        .insert_component(body, Transform3D::from_xyz(x, 0.0, 0.0));
}

fn pose_3d(game: &mut Game, body: Entity, x: f32, velocity: f32) {
    place_3d(game, body, x);
    game.app.world.insert_resource(BodyPoses3D(vec![BodyPose3D {
        entity: body,
        position: Vec3::new(x, 0.0, 0.0),
        rotation: Quat::IDENTITY,
        linear_velocity: Vec3::new(0.0, velocity, 0.0),
        angular_velocity: Vec3::ZERO,
    }]));
}

#[test]
fn a_script_move_of_a_body_from_a_failed_step_stays_when_the_next_step_has_a_pose() {
    let old_pose = 0.0;
    let failed_pose = 3.0;
    for next_pose in [old_pose, failed_pose, 4.0] {
        let mut game = Game::start();
        game.app.world.despawn(game.target);
        let breaker = add_scripted(&mut game.app, "ThrowOnSignal");
        game.app
            .world
            .insert_component(breaker, Tag("target".to_owned()));
        game.breakers[0] = breaker;
        game.target = breaker;
        game.add_body();
        pose_target(&mut game, old_pose, 0.0);
        game.good_step();
        pose_target(&mut game, failed_pose, -2.0);
        game.failed_step(0);

        pose_target(&mut game, next_pose, -1.0);
        game.good_step();

        assert_eq!(x(&game.app, breaker), 5.0, "after the pose {next_pose}");
        assert_eq!(game.reported().rotation, -1.0, "the velocity");
    }
}
