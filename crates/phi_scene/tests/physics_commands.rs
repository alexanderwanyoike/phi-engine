use phi_core::{Transform3D, World};
use phi_scene::{apply_scene_command, Collider3D, CollisionLayerNames, SceneCommand};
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
