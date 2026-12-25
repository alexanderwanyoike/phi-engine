use super::*;
use phi_scene::{PrefabDocument, PrefabLibrary, SceneDocument, SceneLibrary};
use std::collections::BTreeMap;

#[test]
fn a_prefab_with_an_unknown_collision_layer_gives_an_error_and_keeps_the_scene() {
    let mut app = start_with(|app| {
        let prefab: PrefabDocument = serde_json::from_str(
            r#"{"version":8,"root":{"name":"Crate","collider2d":{"layers":["props"]}}}"#,
        )
        .unwrap();
        let scene: SceneDocument =
            serde_json::from_str(r#"{"version":8,"entities":[{"prefab":"prefabs/crate.pfb"}]}"#)
                .unwrap();
        app.world.insert_resource(
            PrefabLibrary::new(BTreeMap::from([("prefabs/crate.pfb".to_owned(), prefab)])).unwrap(),
        );
        app.world
            .insert_resource(SceneLibrary::new(BTreeMap::from([(
                "scenes/crates.scn".to_owned(),
                scene,
            )])));
        set_property(
            app,
            "Switch",
            "SceneSwitch",
            "next",
            Value::from("scenes/crates.scn"),
        );
    });

    press_next(&mut app);

    let error = script_error(&app).expect("the scene change gives an error");
    assert!(
        error.contains("prefabs/crate.pfb")
            && error.contains("root.collider2d.layers[0]")
            && error.contains("props"),
        "{error}"
    );
    assert_eq!(names(&app), FIRST_SCENE);
}
