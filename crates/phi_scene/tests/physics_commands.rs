use phi_core::{Transform2D, Transform3D, World};
use phi_scene::{apply_scene_command, Collider2D, Collider3D, CollisionLayerNames, SceneCommand};
use serde_json::json;

#[test]
fn a_collider_command_refuses_an_unknown_layer_before_it_changes_the_entity() {
    let mut world = World::new();
    world.insert_resource(CollisionLayerNames(vec![
        "world".to_owned(),
        "props".to_owned(),
    ]));
    let entity = world.spawn();
    world.insert_component(entity, Transform3D::default());
    world.insert_component(entity, Collider3D::default());

    let command: SceneCommand = serde_json::from_value(json!({
        "type": "set_collider3d",
        "id": entity.to_u64(),
        "collider": {"mask": ["ghost"]}
    }))
    .expect("a collider command");
    let error = apply_scene_command(&mut world, command)
        .unwrap_err()
        .to_string();
    assert!(error.contains("ghost"), "{error}");
    assert!(error.contains("collider3d.mask[0]"), "{error}");
    assert_eq!(
        world.get_component::<Collider3D>(entity),
        Some(&Collider3D::default())
    );
}

#[test]
fn a_collider_command_sets_a_known_2d_layer_and_removes_the_collider() {
    let mut world = World::new();
    world.insert_resource(CollisionLayerNames(vec![
        "world".to_owned(),
        "props".to_owned(),
    ]));
    let entity = world.spawn();
    world.insert_component(entity, Transform2D::default());
    let collider = Collider2D {
        layers: vec!["props".to_owned()],
        mask: Some(vec!["world".to_owned()]),
        ..Collider2D::default()
    };
    let id = entity.to_u64();
    apply_scene_command(
        &mut world,
        SceneCommand::SetCollider2D {
            id,
            collider: Some(collider.clone()),
        },
    )
    .unwrap();
    assert_eq!(world.get_component::<Collider2D>(entity), Some(&collider));
    apply_scene_command(
        &mut world,
        SceneCommand::SetCollider2D { id, collider: None },
    )
    .unwrap();
    assert!(world.get_component::<Collider2D>(entity).is_none());
}
