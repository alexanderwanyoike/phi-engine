use phi_core::{App, Stage, Transform2D, Transform3D, World};
use phi_scene::{
    apply_scene_command, Collider2D, Collider3D, CollisionLayerNames, CommandQueue, SceneCommand,
    SceneError, ScenePlugin,
};
use serde_json::json;

#[test]
fn a_collider_command_refuses_an_unknown_layer_before_it_changes_the_entity() {
    let mut world = World::new();
    world.insert_resource(
        CollisionLayerNames::new(vec!["world".to_owned(), "props".to_owned()]).unwrap(),
    );
    world.spawn();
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
    assert!(
        error.contains(&format!("entity {}", entity.to_u64())),
        "{error}"
    );
    assert_eq!(
        world.get_component::<Collider3D>(entity),
        Some(&Collider3D::default())
    );
}

#[test]
fn a_queued_collider_command_reports_its_rejection() {
    let mut app = App::new();
    app.add_plugin(ScenePlugin);
    let entity = app.world.spawn();
    app.world.insert_component(entity, Collider3D::default());
    let collider = Collider3D {
        mask: Some(vec!["ghost".to_owned()]),
        ..Collider3D::default()
    };
    app.world
        .resource_or_default::<CommandQueue>()
        .push(SceneCommand::SetCollider3D {
            id: entity.to_u64(),
            collider: Some(collider),
        });
    app.add_system(Stage::Update, move |world| {
        let rejected = world.read_events::<SceneError>();
        assert_eq!(rejected.len(), 1, "the command queue reports its rejection");
        let error = rejected[0].to_string();
        assert!(
            error.contains("ghost") && error.contains("collider3d.mask[0]"),
            "{error}"
        );
        assert_eq!(
            world.get_component::<Collider3D>(entity),
            Some(&Collider3D::default())
        );
    });
    app.tick(1.0 / 60.0);
}

#[test]
fn a_collider_command_sets_a_known_2d_layer_and_removes_the_collider() {
    let mut world = World::new();
    world.insert_resource(
        CollisionLayerNames::new(vec!["world".to_owned(), "props".to_owned()]).unwrap(),
    );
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
