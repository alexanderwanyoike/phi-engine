//! Tests the scene command that pushes a 2D body.

use phi_core::{Entity, Transform2D, Transform3D, Vec2, World};
use phi_scene::{
    apply_scene_command, set_parent, Body, BodyImpulses2D, BodyKind, KeepTransform, SceneCommand,
};
use serde_json::json;

/// Reads the command from JSON, as a tool sends it.
fn impulse_2d(entity: Entity, impulse: [f32; 2]) -> SceneCommand {
    serde_json::from_value(json!({
        "type": "apply_impulse_2d",
        "id": entity.to_u64(),
        "impulse": impulse
    }))
    .unwrap()
}

fn spawn_body_2d(world: &mut World, kind: BodyKind) -> Entity {
    let entity = world.spawn();
    world.insert_component(entity, Transform2D::default());
    let body = Body {
        kind,
        ..Body::default()
    };
    world.insert_component(entity, body);
    entity
}

#[test]
fn a_2d_impulse_waits_for_the_next_step_of_a_dynamic_2d_body() {
    let mut world = World::new();
    let entity = spawn_body_2d(&mut world, BodyKind::Dynamic);
    apply_scene_command(&mut world, impulse_2d(entity, [1.0, 2.0])).unwrap();
    let queue = world.get_resource::<BodyImpulses2D>().unwrap();
    assert_eq!(queue.0.len(), 1);
    assert_eq!(queue.0[0].entity, entity);
    assert_eq!(queue.0[0].impulse, Vec2::new(1.0, 2.0));
}

#[test]
fn a_2d_impulse_needs_a_live_dynamic_2d_body_and_an_invertible_parent() {
    let mut world = World::new();
    let still = spawn_body_2d(&mut world, BodyKind::Static);
    let deep = spawn_body_2d(&mut world, BodyKind::Dynamic);
    world.insert_component(deep, Transform3D::default());
    let gone = spawn_body_2d(&mut world, BodyKind::Dynamic);
    world.despawn(gone);
    let flat_parent = world.spawn();
    let flat = Transform2D::default().with_scale(0.0, 1.0);
    world.insert_component(flat_parent, flat);
    let child = spawn_body_2d(&mut world, BodyKind::Dynamic);
    set_parent(&mut world, child, Some(flat_parent), KeepTransform::Local).unwrap();

    for (entity, reason) in [
        (still, "needs a dynamic 2D body to receive an impulse"),
        (deep, "needs a dynamic 2D body to receive an impulse"),
        (gone, "does not exist or was despawned"),
        (child, "cannot receive an impulse under singular parent"),
    ] {
        let error = apply_scene_command(&mut world, impulse_2d(entity, [1.0, 0.0])).unwrap_err();
        assert!(error.to_string().contains(reason), "{error}");
    }
    assert!(world.get_resource::<BodyImpulses2D>().is_none());
}
