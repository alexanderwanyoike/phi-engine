use std::path::Path;

use phi_core::{App, Color, Entity, Name, Transform2D, Transform3D, Vec3};
use phi_scene::{
    CameraClear, ClipPlane, RenderTextureSize, RenderTextures, ScenePlugin, ScriptAttachment,
    ScriptComponents, TextureCamera2D, TextureCamera3D, ViewLayer, ViewLayerNames,
    ViewLayerSelection,
};
use phi_script::{ScriptPlugin, ScriptRuntime, ScriptSource};

fn add(app: &mut App, component: &str) -> Entity {
    let entity = app.world.spawn();
    app.world.insert_component(
        entity,
        ScriptComponents(vec![ScriptAttachment {
            component: component.to_owned(),
            props: serde_json::Map::new(),
        }]),
    );
    entity
}

fn find(app: &App, name: &str) -> Entity {
    app.world
        .entities()
        .into_iter()
        .find(|&entity| {
            app.world
                .get_component::<Name>(entity)
                .is_some_and(|value| value.0 == name)
        })
        .unwrap()
}

#[test]
fn scripts_read_and_change_texture_cameras_and_layers_and_spawn_new_ones() {
    let mut app = App::new();
    let script =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/texture_camera_data/index.ts");
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(script)));
    let targets = RenderTextures::new(
        [
            ("portal-view".to_owned(), RenderTextureSize::Pixels(64, 64)),
            ("map".to_owned(), RenderTextureSize::Pixels(64, 64)),
        ]
        .into(),
    )
    .unwrap();
    let portal = targets.get("portal-view").unwrap().0;
    let map = targets.get("map").unwrap().0;
    let names = ViewLayerNames::new(vec!["portal".to_owned(), "minimap".to_owned()]).unwrap();
    let layer = |name: &str| names.layer(name).unwrap();
    let mask = |list: &[&str]| {
        names
            .mask(&ViewLayerSelection::Names(
                list.iter().map(|name| (*name).to_owned()).collect(),
            ))
            .unwrap()
    };
    app.insert_resource(targets);
    app.insert_resource(names.clone());

    let lens3d = add(&mut app, "Lens3D");
    app.world.insert_component(lens3d, Transform3D::default());
    app.world.insert_component(lens3d, layer("portal"));
    app.world.insert_component(
        lens3d,
        TextureCamera3D {
            order: 3,
            layers: mask(&["default", "portal"]),
            ..TextureCamera3D::new(portal)
        },
    );

    let lens2d = add(&mut app, "Lens2D");
    app.world.insert_component(lens2d, Transform2D::default());
    app.world
        .insert_component(lens2d, TextureCamera2D::new(map));

    app.step_frames(1, 1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
    assert_eq!(
        *app.world.get_component::<ViewLayer>(lens3d).unwrap(),
        layer("minimap")
    );
    assert_eq!(
        *app.world.get_component::<TextureCamera3D>(lens3d).unwrap(),
        TextureCamera3D {
            target: map,
            order: -10,
            active: false,
            fov_y_degrees: 70.0,
            near: 0.25,
            far: 320.0,
            clear: CameraClear::Color(Color::rgb(0.25, 0.5, 0.75)),
            layers: mask(&["default", "minimap"]),
            clip_plane: Some(ClipPlane {
                point: Vec3::new(1.0, 2.0, 3.0),
                normal: Vec3::new(0.0, 0.0, -2.0),
            }),
        }
    );
    assert_eq!(
        *app.world.get_component::<TextureCamera2D>(lens2d).unwrap(),
        TextureCamera2D {
            target: portal,
            order: 4,
            active: false,
            half_height: 20.0,
            clear: CameraClear::Color(Color::rgba(0.5, 0.25, 0.125, 1.0)),
            layers: mask(&["minimap"]),
        }
    );

    let spawned = find(&app, "SpawnedLens");
    assert!(app.world.get_component::<Transform3D>(spawned).is_some());
    assert_eq!(
        *app.world.get_component::<ViewLayer>(spawned).unwrap(),
        layer("portal")
    );
    assert_eq!(
        *app.world.get_component::<TextureCamera3D>(spawned).unwrap(),
        TextureCamera3D {
            fov_y_degrees: 60.0,
            near: 0.5,
            far: 500.0,
            layers: mask(&["portal"]),
            ..TextureCamera3D::new(portal)
        }
    );
    let spawned = find(&app, "SpawnedMap");
    assert!(app.world.get_component::<Transform2D>(spawned).is_some());
    assert_eq!(
        *app.world.get_component::<TextureCamera2D>(spawned).unwrap(),
        TextureCamera2D {
            half_height: 30.0,
            ..TextureCamera2D::new(map)
        }
    );
}

#[test]
fn a_spawned_prefab_gives_the_script_its_view_data_in_the_same_step() {
    use phi_scene::{PrefabDocument, PrefabLibrary};
    use serde_json::json;

    let mut app = App::new();
    app.add_plugin(ScenePlugin)
        .add_plugin(ScriptPlugin::new(ScriptSource::Watched(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/texture_camera_data/index.ts"),
        )));
    let targets = RenderTextures::new(
        [
            ("portal-view".to_owned(), RenderTextureSize::Pixels(64, 64)),
            ("map".to_owned(), RenderTextureSize::Pixels(64, 64)),
        ]
        .into(),
    )
    .unwrap();
    let map = targets.get("map").unwrap().0;
    let portal = targets.get("portal-view").unwrap().0;
    let names = ViewLayerNames::new(vec!["portal".to_owned(), "minimap".to_owned()]).unwrap();
    let prefab: PrefabDocument = serde_json::from_value(json!({
        "version": 19,
        "root": {
            "name": "ViewPrefab",
            "transform3d": {"position": [0, 0, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]},
            "view_layer": "portal",
            "texture_camera3d": {"target": "portal-view"},
            "children": [{
                "name": "MapLens",
                "transform2d": {"position": [0, 0], "rotation": 0, "scale": [1, 1], "z": 0},
                "texture_camera2d": {"target": "map", "layers": ["default"]}
            }]
        }
    }))
    .unwrap();
    app.insert_resource(targets)
        .insert_resource(names.clone())
        .insert_resource(
            PrefabLibrary::new([("prefabs/view.pfb".to_owned(), prefab)].into()).unwrap(),
        );
    add(&mut app, "ViewPrefabProbe");
    app.step_frames(1, 1.0 / 60.0);
    assert_eq!(
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .last_error(),
        None
    );
    let root = find(&app, "ViewPrefab");
    let child = find(&app, "MapLens");
    assert_eq!(
        *app.world.get_component::<ViewLayer>(root).unwrap(),
        ViewLayer::default()
    );
    let lens = app.world.get_component::<TextureCamera3D>(root).unwrap();
    assert_eq!(lens.target, portal);
    assert_eq!(
        lens.layers,
        names
            .mask(&ViewLayerSelection::Names(vec!["minimap".to_owned()]))
            .unwrap()
    );
    let lens = app.world.get_component::<TextureCamera2D>(child).unwrap();
    assert_eq!(lens.target, map);
    assert_eq!(lens.half_height, 24.0);
}
