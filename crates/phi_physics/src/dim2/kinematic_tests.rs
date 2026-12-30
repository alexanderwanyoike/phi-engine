use phi_core::{App, Entity, Stage, Transform2D, Vec2};
use phi_scene::{Body, BodyKind};
use rapier2d::math::Vector;

use super::unit_square::unit_square;
use crate::{Physics2DPlugin, PhysicsSettings, PhysicsWorld2D};

const DT: f32 = 1.0 / 60.0;

fn app() -> App {
    let mut app = App::new();
    app.insert_resource(PhysicsSettings {
        gravity_2d: Vec2::ZERO,
        ..Default::default()
    });
    app.add_plugin(Physics2DPlugin);
    app
}

fn spawn(app: &mut App, x: f32, kind: BodyKind) -> Entity {
    let entity = app.world.spawn();
    app.world
        .insert_component(entity, Transform2D::from_xy(x, 0.0));
    app.world.insert_component(entity, unit_square());
    app.world.insert_component(
        entity,
        Body {
            kind,
            ..Default::default()
        },
    );
    entity
}

fn move_right(app: &mut App, entity: Entity, distance: f32) {
    app.world
        .get_component_mut::<Transform2D>(entity)
        .unwrap()
        .position
        .x += distance;
}

#[test]
fn a_direct_kinematic_transform_edit_teleports_without_velocity() {
    let mut app = app();
    let entity = spawn(&mut app, 0.0, BodyKind::Kinematic);
    app.tick(DT);
    move_right(&mut app, entity, 3.0);
    app.tick(DT);

    let physics = app.world.get_resource::<PhysicsWorld2D>().unwrap();
    let body = physics.body(entity).unwrap();
    assert_eq!(body.translation(), Vector::new(3.0, 0.0));
    assert_eq!(
        body.linvel(),
        Vector::ZERO,
        "a direct edit must not move other bodies"
    );
}

#[test]
fn a_kinematic_body_moving_during_a_fixed_step_pushes_a_dynamic_body() {
    let mut app = app();
    let pusher = spawn(&mut app, 0.0, BodyKind::Kinematic);
    let pushed = spawn(&mut app, 1.0, BodyKind::Dynamic);
    app.tick(DT);
    app.add_system(Stage::FixedUpdate, move |world| {
        world
            .get_component_mut::<Transform2D>(pusher)
            .unwrap()
            .position
            .x += 0.1;
    });
    app.step_frames(5, DT);

    let physics = app.world.get_resource::<PhysicsWorld2D>().unwrap();
    let speed = physics.body(pusher).unwrap().linvel().x;
    assert!(
        (speed - 0.1 / DT).abs() < 0.01,
        "motion must give the body velocity: {speed}"
    );
    let x = physics.body(pushed).unwrap().translation().x;
    assert!(
        x > 1.2,
        "the kinematic body must push the dynamic body: {x}"
    );
}
