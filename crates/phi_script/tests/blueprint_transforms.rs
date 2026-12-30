use std::path::Path;

use phi_core::{App, Name, Transform2D, Transform3D, Vec2, Vec3};
use phi_scene::{
    Collider2D, Collider3D, ColliderShape2D, Mesh3D, PrefabDocument, PrefabLibrary, ScenePlugin,
    ScriptAttachment, ScriptComponents, Sprite2D,
};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

#[test]
fn blueprints_place_their_meshes_sprites_and_colliders_in_rust_and_scripts() {
    let prefab: PrefabDocument = serde_json::from_value(serde_json::json!({
        "version":16,
        "root":{"name":"room","transform3d":{"position":[0,0,0],"rotation":[0,0,0,1],"scale":[1,1,1]}}
    })).unwrap();
    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .insert_resource(
            PrefabLibrary::new([("prefabs/room.pfb".to_owned(), prefab)].into()).unwrap(),
        )
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/blueprint_transforms/index.ts"),
        )));
    let actor = app.world.spawn();
    app.world.insert_component(
        actor,
        ScriptComponents(vec![ScriptAttachment {
            component: "PlaceEntities".to_owned(),
            props: Default::default(),
        }]),
    );
    app.tick(1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .first_error(),
        None
    );
    let named = |name: &str| {
        app.world
            .query::<Name>()
            .into_iter()
            .find(|(_, item)| item.0 == name)
            .unwrap()
            .0
    };
    let three = named("three");
    let transform = app.world.get_component::<Transform3D>(three).unwrap();
    assert_eq!(transform.position, Vec3::new(3.0, 4.0, 5.0));
    assert_eq!(transform.scale, Vec3::splat(2.0));
    assert!(app.world.get_component::<Mesh3D>(three).is_some());
    assert!(app.world.get_component::<Collider3D>(three).is_some());
    let two = named("two");
    let transform = app.world.get_component::<Transform2D>(two).unwrap();
    assert_eq!(transform.position, Vec2::new(6.0, 7.0));
    assert_eq!(transform.scale, Vec2::new(2.0, 3.0));
    assert!(app.world.get_component::<Sprite2D>(two).is_some());
    let collider = app.world.get_component::<Collider2D>(two).unwrap();
    assert_eq!(
        collider.shape,
        ColliderShape2D::Rectangle {
            half_extents: Vec2::ONE
        }
    );
    assert_eq!(collider, &Collider2D::default());
    let copy = app
        .world
        .get_component::<Transform3D>(named("copy"))
        .unwrap();
    assert_eq!(copy.position, Vec3::new(8.0, 9.0, 10.0));
    assert_eq!(copy.scale, Vec3::new(4.0, 5.0, 6.0));
    let provided = app
        .world
        .get_component::<Transform3D>(named("provided"))
        .unwrap();
    assert_eq!(provided.position, Vec3::new(10.0, 11.0, 12.0));
    assert_eq!(provided.scale, Vec3::new(3.0, 4.0, 5.0));
    assert_eq!(app.world.entity_count(), 5);
}
