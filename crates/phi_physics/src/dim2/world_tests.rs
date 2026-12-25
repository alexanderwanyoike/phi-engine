//! What the 2D world does with entities that come, go and change.

use phi_core::{App, Entity, Stage, Transform2D, Vec2};
use phi_scene::{
    export_scene, load_scene_into_world, Body, BodyImpulse2D, BodyImpulses2D, BodyKind,
};

use super::unit_square::unit_square;
use crate::{Physics2DPlugin, PhysicsWorld2D};

const DT: f32 = 1.0 / 60.0;

fn weightless() -> Body {
    Body {
        kind: BodyKind::Dynamic,
        gravity_scale: 0.0,
        ..Default::default()
    }
}

fn app() -> App {
    let mut app = App::new();
    app.add_plugin(Physics2DPlugin);
    app
}

fn position(app: &App, entity: Entity) -> Vec2 {
    app.world
        .get_component::<Transform2D>(entity)
        .expect("a 2D transform")
        .position
}

fn push(app: &mut App, entity: Entity) {
    app.world
        .resource_or_default::<BodyImpulses2D>()
        .0
        .push(BodyImpulse2D {
            entity,
            impulse: Vec2::X,
            at: None,
        });
}

#[test]
fn a_scene_load_in_render_resets_rapier_before_the_next_step() {
    let error = |physics: &PhysicsWorld2D| {
        physics
            .rapier
            .integration_parameters
            .normalized_allowed_linear_error
    };
    let mut app = app();
    app.world
        .get_resource_mut::<PhysicsWorld2D>()
        .unwrap()
        .rapier
        .integration_parameters
        .normalized_allowed_linear_error = 0.25;
    let empty_scene = export_scene(&app.world).unwrap();
    let mut loaded = false;
    app.add_system(Stage::Render, move |world| {
        if !loaded {
            load_scene_into_world(world, &empty_scene).unwrap();
            loaded = true;
        }
    });

    app.step_frames(2, DT);
    assert_eq!(
        error(app.world.get_resource().unwrap()),
        error(&PhysicsWorld2D::default()),
        "a completed scene load must discard the old Rapier world"
    );
}

#[test]
fn a_collider_with_no_transform_starts_at_the_origin() {
    let mut app = app();
    let entity = app.world.spawn();
    app.world.insert_component(entity, unit_square());
    app.tick(DT);

    let physics = app.world.get_resource::<PhysicsWorld2D>().unwrap();
    let place = physics.body(entity).expect("a body").translation();
    assert_eq!(place.to_array(), [0.0, 0.0]);
}

#[test]
fn a_dynamic_collider_without_a_transform_starts_at_the_origin_and_writes_its_pose() {
    let mut app = app();
    let entity = app.world.spawn();
    app.world.insert_component(entity, unit_square());
    app.world.insert_component(
        entity,
        Body {
            gravity_scale: 1.0,
            ..weightless()
        },
    );

    app.step_frames(3, DT);
    let position = position(&app, entity);
    assert_eq!(position.x, 0.0);
    assert!((-0.1..0.0).contains(&position.y), "{position}");
}

#[test]
fn an_impulse_to_a_removed_entity_does_not_move_its_reused_slot() {
    let mut app = app();
    let old = app.world.spawn();
    app.world.insert_component(old, weightless());
    app.world.insert_component(old, Transform2D::default());
    push(&mut app, old);

    app.world.despawn(old);
    let replacement = app.world.spawn();
    assert_eq!(old.index, replacement.index);
    assert_ne!(old, replacement);
    app.world.insert_component(replacement, weightless());
    app.world
        .insert_component(replacement, Transform2D::default());
    app.tick(DT);

    assert_eq!(position(&app, replacement), Vec2::ZERO);
    let queued = app.world.get_resource::<BodyImpulses2D>().unwrap();
    assert!(queued.0.is_empty());
}

#[test]
fn a_queued_impulse_moves_only_a_dynamic_body() {
    for (kind, moves) in [(BodyKind::Dynamic, true), (BodyKind::Static, false)] {
        let mut app = app();
        let entity = app.world.spawn();
        app.world.insert_component(entity, weightless());
        app.world.insert_component(entity, Transform2D::default());
        push(&mut app, entity);
        app.world.insert_component(
            entity,
            Body {
                kind,
                ..weightless()
            },
        );
        app.tick(DT);

        assert_eq!(position(&app, entity).x > 0.0, moves, "{kind:?}");
        let queued = app.world.get_resource::<BodyImpulses2D>().unwrap();
        assert!(queued.0.is_empty());
    }
}
