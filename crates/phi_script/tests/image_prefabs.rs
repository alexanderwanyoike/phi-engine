use std::path::Path;

use phi_asset::{AssetPlugin, AssetServer, MemoryReader};
use phi_core::{App, Name};
use phi_scene::{
    PrefabDocument, PrefabLibrary, ScenePlugin, ScriptAttachment, ScriptComponents, Sprite2D,
};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

#[test]
fn a_script_waits_for_a_prefab_image_before_spawning() {
    let reader = MemoryReader::default();
    reader
        .insert(
            "assets/images/sheet.png",
            include_bytes!("fixtures/sprite_regions/sheet.png").to_vec(),
        )
        .unwrap();
    let prefab: PrefabDocument = serde_json::from_value(serde_json::json!({
        "version": 16,
        "root": {"name": "image", "transform2d": {"position":[0,0],"rotation":0,"scale":[1,1],"z":0}, "sprite2d": {"color":{"r":1,"g":1,"b":1,"a":1},"emissive":1,"shape":"quad","visible":true,"image": "assets/images/sheet.png"}}
    })).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(AssetPlugin)
        .add_plugin(ScenePlugin);
    app.insert_resource(
        PrefabLibrary::new([("prefabs/image.pfb".to_owned(), prefab)].into()).unwrap(),
    )
    .add_plugin(ScriptPlugin::new(ScriptSource::Watched(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/image_prefab/index.ts"),
    )));
    let actor = app.world.spawn();
    app.world.insert_component(
        actor,
        ScriptComponents(vec![ScriptAttachment {
            component: "SpawnImagePrefab".to_owned(),
            props: Default::default(),
        }]),
    );
    app.tick(0.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .first_error(),
        None
    );
    assert_eq!(app.world.entities(), vec![actor]);
    app.tick(1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .first_error(),
        None
    );
    let copy = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, name)| name.0 == "copy")
        .unwrap()
        .0;
    let sprite = app.world.get_component::<Sprite2D>(copy).unwrap();
    assert_eq!(
        app.world
            .get_resource::<AssetServer>()
            .unwrap()
            .path(sprite.image.unwrap().image_handle().unwrap())
            .unwrap()
            .to_string(),
        "assets/images/sheet.png"
    );
}
