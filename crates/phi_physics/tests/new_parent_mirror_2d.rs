//! A kinematic body with a mirror on the y axis, or under a new parent with that mirror, keeps
//! its angle when it gets the new parent in a fixed step. So it does not sweep by a half turn and
//! push a body beside it.

use std::cell::Cell;

use phi_core::{App, Entity, Stage, Transform2D, Vec2};
use phi_physics::{Physics2DPlugin, PhysicsSettings, PhysicsWorld2D};
use phi_scene::{set_parent, Body, BodyKind, Collider2D, ColliderShape2D, KeepTransform};

const DT: f32 = 1.0 / 60.0;

fn spawn(app: &mut App, transform: Transform2D, half_extents: Vec2, kind: BodyKind) -> Entity {
    let entity = app.world.spawn();
    app.world.insert_component(entity, transform);
    app.world.insert_component(
        entity,
        Collider2D {
            shape: ColliderShape2D::Rectangle { half_extents },
            ..Default::default()
        },
    );
    app.world.insert_component(
        entity,
        Body {
            kind,
            ..Default::default()
        },
    );
    entity
}

/// The box stands on the bar near its right end, so a turn of the bar hits it.
fn check(bar_scale: Vec2, parent_scale: Vec2) {
    let mut app = App::new();
    app.insert_resource(PhysicsSettings {
        gravity_2d: Vec2::ZERO,
        ..Default::default()
    });
    app.add_plugin(Physics2DPlugin);
    let parent = app.world.spawn();
    app.world.insert_component(
        parent,
        Transform2D::from_xy(0.0, 0.0).with_scale(parent_scale.x, parent_scale.y),
    );
    let bar = spawn(
        &mut app,
        Transform2D::from_xy(0.0, 0.0).with_scale(bar_scale.x, bar_scale.y),
        Vec2::new(1.0, 0.25),
        BodyKind::Kinematic,
    );
    let crate_box = spawn(
        &mut app,
        Transform2D::from_xy(0.8, 0.5),
        Vec2::splat(0.25),
        BodyKind::Dynamic,
    );
    app.tick(DT);
    let done = Cell::new(false);
    app.add_system(Stage::FixedUpdate, move |world| {
        if !done.replace(true) {
            set_parent(world, bar, Some(parent), KeepTransform::World).unwrap();
        }
    });
    app.step_frames(5, DT);

    let local = *app.world.get_component::<Transform2D>(bar).unwrap();
    assert!(
        local.rotation.abs() < 1e-6 && local.scale == bar_scale * parent_scale,
        "the bar has a new angle or mirror: {local:?}"
    );
    let physics = app.world.get_resource::<PhysicsWorld2D>().unwrap();
    let angle = physics.body(bar).unwrap().rotation().angle();
    assert!(angle.abs() < 1e-3, "the bar turned to {angle} rad");
    let pushed = physics.body(crate_box).unwrap().linvel().length();
    assert!(pushed < 1e-3, "the box moves at {pushed} m/s");
}

#[test]
fn a_mirrored_kinematic_body_that_gets_a_new_parent_does_not_push_a_body_beside_it() {
    check(Vec2::new(1.0, -1.0), Vec2::ONE);
}

#[test]
fn a_kinematic_body_that_gets_a_mirrored_new_parent_does_not_push_a_body_beside_it() {
    check(Vec2::ONE, Vec2::new(1.0, -1.0));
}
