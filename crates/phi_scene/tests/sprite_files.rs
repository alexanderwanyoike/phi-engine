use std::collections::BTreeMap;
use std::time::Duration;

use image::{codecs::png::PngEncoder, ExtendedColorType, ImageEncoder};
use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::{App, Color};
use phi_scene::{
    export_scene, load_scene_into_world, ImageFilter, ImageRegion, PrefabDocument, PrefabLibrary,
    SceneDocument, ScenePlugin, Sprite2D,
};
use serde_json::{json, Value};

const PATH: &str = "assets/images/sheet.png";
const OTHER: &str = "assets/images/other.png";

fn sprite(path: &str, width: u32, shape: &str) -> Value {
    json!({
        "color": Color::WHITE,
        "emissive": 1.0,
        "shape": shape,
        "visible": true,
        "image": path,
        "region": { "x": 1, "y": 0, "width": width, "height": 1 },
        "filter": "pixelated"
    })
}

fn app() -> App {
    let mut bytes = Vec::new();
    PngEncoder::new(&mut bytes)
        .write_image(&[255; 16], 2, 2, ExtendedColorType::Rgba8)
        .unwrap();
    let reader = MemoryReader::default();
    reader.insert(PATH, bytes.clone()).unwrap();
    reader.insert(OTHER, bytes).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin);
    let paths = [
        AssetPath::new(PATH).unwrap(),
        AssetPath::new(OTHER).unwrap(),
    ];
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.hold(paths.clone());
    server.wait_ready(&paths, Duration::from_secs(2)).unwrap();
    app
}

fn scene(sprite: Value) -> SceneDocument {
    serde_json::from_value(json!({
        "version": 8,
        "entities": [{"name": "sprite", "sprite2d": sprite}]
    }))
    .unwrap()
}

#[test]
fn an_image_path_round_trips_through_a_typed_sprite_handle() {
    let node = sprite(PATH, 1, "quad");
    let scene = scene(node.clone());
    let paths = scene
        .asset_paths(
            &PrefabLibrary::default(),
            &phi_scene::CollisionLayerNames::default(),
        )
        .unwrap();
    assert_eq!(
        paths.into_iter().collect::<Vec<_>>(),
        [AssetPath::new(PATH).unwrap()]
    );
    let mut app = app();
    let entity = load_scene_into_world(&mut app.world, &scene).unwrap()[0];
    let sprite = app.world.get_component::<Sprite2D>(entity).unwrap();
    let server = app.world.get_resource::<AssetServer>().unwrap();
    assert_eq!(
        server
            .path(sprite.image.unwrap().image_handle().unwrap())
            .unwrap()
            .to_string(),
        PATH
    );
    assert_eq!(
        sprite.region,
        Some(ImageRegion {
            x: 1,
            y: 0,
            width: 1,
            height: 1
        })
    );
    assert_eq!(sprite.filter, ImageFilter::Pixelated);
    let exported = serde_json::to_value(export_scene(&app.world).unwrap()).unwrap();
    assert_eq!(exported["version"], phi_scene::SCENE_VERSION);
    assert_eq!(exported["entities"][0]["sprite2d"], node);
}

#[test]
fn an_image_with_a_non_quad_shape_has_a_field_error() {
    let error = serde_json::from_value::<SceneDocument>(json!({
        "version": 8,
        "entities": [{"sprite2d": sprite(PATH, 1, "circle")}]
    }))
    .unwrap_err()
    .to_string();
    assert!(
        error.contains("entities[0].sprite2d") && error.contains("quad"),
        "{error}"
    );
}

#[test]
fn an_out_of_bounds_region_does_not_replace_the_current_scene() {
    let mut app = app();
    let old = app.world.spawn();
    let error = load_scene_into_world(&mut app.world, &scene(sprite(PATH, 2, "quad"))).unwrap_err();
    assert!(
        matches!(error, phi_scene::ScenePrepareError::Sprite(_)),
        "{error}"
    );
    let error = error.to_string();
    assert!(
        error.contains(PATH) && error.contains("entities[0].sprite2d") && error.contains("region"),
        "{error}"
    );
    assert_eq!(app.world.entities(), [old]);
}

#[test]
fn a_prefab_image_override_is_included_in_the_hold_and_resolved() {
    let prefab: PrefabDocument = serde_json::from_value(json!({
        "version": 8,
        "root": { "sprite2d": sprite(PATH, 1, "quad") }
    }))
    .unwrap();
    let library =
        PrefabLibrary::new(BTreeMap::from([("prefabs/sprite.pfb".to_owned(), prefab)])).unwrap();
    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 8,
        "entities": [{ "prefab": "prefabs/sprite.pfb", "props": {"Sprite2D": {"image": OTHER}} }]
    }))
    .unwrap();
    let paths = scene
        .asset_paths(&library, &phi_scene::CollisionLayerNames::default())
        .unwrap();
    assert!(paths.contains(&AssetPath::new(PATH).unwrap()));
    assert!(paths.contains(&AssetPath::new(OTHER).unwrap()));
    let mut app = app();
    app.insert_resource(library);
    let entity = load_scene_into_world(&mut app.world, &scene).unwrap()[0];
    let sprite = app.world.get_component::<Sprite2D>(entity).unwrap();
    let server = app.world.get_resource::<AssetServer>().unwrap();
    assert_eq!(
        server
            .path(sprite.image.unwrap().image_handle().unwrap())
            .unwrap()
            .to_string(),
        OTHER
    );
}

#[test]
fn a_shape_change_on_an_image_sprite_is_rejected_before_other_changes() {
    use phi_scene::{apply_scene_command, SceneCommand, UpdateEntityArgs};

    let mut app = app();
    let entity = load_scene_into_world(&mut app.world, &scene(sprite(PATH, 1, "quad"))).unwrap()[0];
    let before = *app.world.get_component::<Sprite2D>(entity).unwrap();
    let patch: UpdateEntityArgs = serde_json::from_value(json!({
        "id": entity.to_u64(), "shape": "circle", "emissive": 4.0
    }))
    .unwrap();
    let error = apply_scene_command(&mut app.world, SceneCommand::UpdateEntity(patch)).unwrap_err();
    assert!(
        error.to_string().contains("quad")
            && error.to_string().contains(&entity.to_u64().to_string())
    );
    assert_eq!(
        *app.world.get_component::<Sprite2D>(entity).unwrap(),
        before
    );
}

#[test]
fn a_corrupt_image_keeps_its_handle_and_does_not_stop_scene_placement() {
    use phi_asset::LoadState;
    let reader = MemoryReader::default();
    reader.insert(PATH, vec![0, 1, 2]).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin);
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.hold([AssetPath::new(PATH).unwrap()]);
    server.complete_held().unwrap();
    let entity = load_scene_into_world(&mut app.world, &scene(sprite(PATH, 1, "quad"))).unwrap()[0];
    let sprite = app.world.get_component::<Sprite2D>(entity).unwrap();
    let server = app.world.get_resource::<AssetServer>().unwrap();
    assert!(matches!(
        server.handle_state(sprite.image.unwrap().image_handle().unwrap()),
        Some(LoadState::Failed(_))
    ));
}

#[test]
fn a_prefab_override_can_remove_optional_image_fields() {
    let prefab: PrefabDocument = serde_json::from_value(json!({
        "version": 8, "root": { "sprite2d": sprite(PATH, 1, "quad") }
    }))
    .unwrap();
    let library =
        PrefabLibrary::new(BTreeMap::from([("prefabs/sprite.pfb".to_owned(), prefab)])).unwrap();
    let mut app = app();
    app.insert_resource(library);
    for props in [
        json!({"region": null}),
        json!({"image": null, "region": null}),
    ] {
        let scene: SceneDocument = serde_json::from_value(json!({
            "version": 8,
            "entities": [{ "prefab": "prefabs/sprite.pfb", "props": {"Sprite2D": props} }]
        }))
        .unwrap();
        let entity = load_scene_into_world(&mut app.world, &scene).unwrap()[0];
        let sprite = app.world.get_component::<Sprite2D>(entity).unwrap();
        assert_eq!(sprite.region, None);
        assert_eq!(sprite.image.is_none(), props.get("image").is_some());
    }
}

#[test]
fn prepared_images_cannot_be_loaded_into_an_unprepared_world() {
    let mut origin = app();
    let doc = scene(sprite(PATH, 1, "quad"));
    let prepared = doc.prepare(&mut origin.world).unwrap();
    let mut target = App::new();
    let old = target.world.spawn();
    assert!(prepared.load(&mut target.world).is_err());
    assert_eq!(target.world.entities(), [old]);
}

#[test]
fn invalid_image_fields_report_the_scene_path() {
    let mut empty = sprite(PATH, 0, "quad");
    let mut no_image = sprite(PATH, 1, "quad");
    no_image.as_object_mut().unwrap().remove("image");
    let invalid = [(&mut empty, "positive"), (&mut no_image, "needs an image")];
    for (sprite, expected) in invalid {
        let error = serde_json::from_value::<SceneDocument>(json!({
            "version": 8, "entities": [{"sprite2d": sprite}]
        }))
        .unwrap_err()
        .to_string();
        assert!(
            error.contains("entities[0].sprite2d") && error.contains(expected),
            "{error}"
        );
    }
    for path in ["assets/models/test.gltf", "assets/images/sheet.png#label"] {
        let error = serde_json::from_value::<SceneDocument>(json!({
            "version": 8, "entities": [{"sprite2d": sprite(path, 1, "quad")}]
        }))
        .unwrap_err()
        .to_string();
        assert!(
            error.contains("entities[0].sprite2d.image") && error.contains(path),
            "{error}"
        );
    }
}

#[test]
fn an_image_not_prepared_for_placement_leaves_the_current_scene() {
    let mut app = App::new();
    let old = app.world.spawn();
    let error = load_scene_into_world(&mut app.world, &scene(sprite(PATH, 1, "quad")))
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("entities[0].sprite2d") && error.contains("not ready"),
        "{error}"
    );
    assert_eq!(app.world.entities(), [old]);
}

fn render_sprite(name: &str) -> Value {
    let mut value = sprite(PATH, 1, "quad");
    value.as_object_mut().unwrap().remove("region");
    value["image"] = json!({"render_texture": name});
    value
}

fn render_textures() -> phi_scene::RenderTextures {
    use phi_scene::RenderTextureSize;
    phi_scene::RenderTextures::new(
        [
            ("view".to_owned(), RenderTextureSize::Scale(0.5)),
            ("fixed".to_owned(), RenderTextureSize::Pixels(64, 64)),
        ]
        .into(),
    )
    .unwrap()
}

#[test]
fn scene_and_prefab_sprites_round_trip_named_render_textures_without_asset_paths() {
    let prefab: PrefabDocument = serde_json::from_value(json!({
        "version":19,"root":{"name":"Prefab screen","sprite2d":render_sprite("fixed")}
    }))
    .unwrap();
    let library = PrefabLibrary::new([("prefabs/screen.pfb".to_owned(), prefab)].into()).unwrap();
    let doc: SceneDocument = serde_json::from_value(json!({
        "version":19,"entities":[
            {"name":"Screen","sprite2d":render_sprite("view")},
            {"prefab":"prefabs/screen.pfb"}
        ]
    }))
    .unwrap();
    assert!(doc
        .asset_paths(&library, &phi_scene::CollisionLayerNames::default())
        .unwrap()
        .is_empty());
    let mut world = phi_core::World::new();
    world.insert_resource(library);
    world.insert_resource(render_textures());
    load_scene_into_world(&mut world, &doc).unwrap();
    let export = serde_json::to_value(export_scene(&world).unwrap()).unwrap();
    assert_eq!(export["entities"][0]["sprite2d"], render_sprite("view"));
    assert_eq!(export["entities"][1]["sprite2d"], render_sprite("fixed"));
}

#[test]
fn render_texture_sprites_cannot_have_pixel_regions() {
    for name in ["view", "fixed"] {
        let mut node = render_sprite(name);
        node["region"] = json!({"x":0,"y":0,"width":1,"height":1});
        let error = serde_json::from_value::<SceneDocument>(json!({
            "version":19,"entities":[{"sprite2d":node}]
        }))
        .unwrap_err()
        .to_string();
        assert!(
            error.contains("sprite2d") && error.contains("region") && error.contains("image file"),
            "{error}"
        );
    }
}

#[test]
fn a_missing_sprite_render_texture_name_does_not_replace_the_world() {
    let doc: SceneDocument = serde_json::from_value(json!({
        "version":19,"entities":[{"name":"Screen","sprite2d":render_sprite("missing")}]
    }))
    .unwrap();
    let mut world = phi_core::World::new();
    world.insert_resource(render_textures());
    let old = world.spawn();
    let error = load_scene_into_world(&mut world, &doc)
        .unwrap_err()
        .to_string();
    for value in ["Screen", "sprite2d.image", "missing", "view", "fixed"] {
        assert!(error.contains(value), "{value:?} missing from {error}");
    }
    assert_eq!(world.entities(), vec![old]);
}

#[test]
fn a_prefab_render_texture_sprite_can_override_its_image_with_a_file() {
    let prefab: PrefabDocument = serde_json::from_value(json!({
        "version":19,"root":{"sprite2d":render_sprite("view")}
    }))
    .unwrap();
    let library = PrefabLibrary::new([("prefabs/screen.pfb".to_owned(), prefab)].into()).unwrap();
    let doc:SceneDocument=serde_json::from_value(json!({
        "version":19,"entities":[{"prefab":"prefabs/screen.pfb","props":{"Sprite2D":{"image":OTHER}}}]
    })).unwrap();
    assert_eq!(
        doc.asset_paths(&library, &phi_scene::CollisionLayerNames::default())
            .unwrap(),
        [AssetPath::new(OTHER).unwrap()].into()
    );
    let mut app = app();
    app.insert_resource(library)
        .insert_resource(render_textures());
    load_scene_into_world(&mut app.world, &doc).unwrap();
    let export = serde_json::to_value(export_scene(&app.world).unwrap()).unwrap();
    assert_eq!(export["entities"][0]["sprite2d"]["image"], OTHER);
}

#[test]
fn a_prefab_override_quotes_an_unknown_key_with_a_dot() {
    let prefab: PrefabDocument = serde_json::from_value(json!({
        "version": 8, "root": { "sprite2d": sprite(PATH, 1, "quad") }
    }))
    .unwrap();
    let library =
        PrefabLibrary::new(BTreeMap::from([("prefabs/sprite.pfb".to_owned(), prefab)])).unwrap();
    let mut app = app();
    app.insert_resource(library);
    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 8,
        "entities": [{ "prefab": "prefabs/sprite.pfb", "props": {"Sprite2D": {"color": {"r.g": 1}}} }]
    }))
    .unwrap();
    let error = load_scene_into_world(&mut app.world, &scene)
        .unwrap_err()
        .to_string();
    assert!(
        error.contains(r#".color["r.g"] is not a property of this component"#),
        "{error}"
    );
}

fn shape_scene(sprite: Value) -> Result<SceneDocument, serde_json::Error> {
    serde_json::from_value(json!({
        "version": 24,
        "entities": [{"name": "shape", "sprite2d": sprite}]
    }))
}

fn load_shape(scene: &SceneDocument) -> (App, Sprite2D) {
    let mut app = App::new();
    app.add_plugin(ScenePlugin);
    let entity = load_scene_into_world(&mut app.world, scene).unwrap()[0];
    let sprite = *app.world.get_component::<Sprite2D>(entity).unwrap();
    (app, sprite)
}

#[test]
fn a_shape_sprite_reads_its_half_size_and_has_a_half_size_of_1_by_default() {
    let base = json!({"color": Color::WHITE, "emissive": 1.0, "shape": "circle", "visible": true});
    let mut sized = base.clone();
    sized["shape_half_size"] = json!(0.5);

    assert_eq!(
        load_shape(&shape_scene(base).unwrap()).1.shape_half_size,
        1.0
    );
    let (app, sprite) = load_shape(&shape_scene(sized).unwrap());
    assert_eq!(sprite.shape_half_size, 0.5);
    let exported = serde_json::to_value(export_scene(&app.world).unwrap()).unwrap();
    assert_eq!(
        exported["entities"][0]["sprite2d"]["shape_half_size"],
        json!(0.5)
    );
}

#[test]
fn a_shape_half_size_that_is_zero_negative_or_too_large_is_an_error() {
    for value in [json!(0.0), json!(-1.0), json!(1e39)] {
        let sprite = json!({
            "color": Color::WHITE, "emissive": 1.0, "shape": "quad", "visible": true,
            "shape_half_size": value
        });
        let error = shape_scene(sprite).unwrap_err().to_string();
        assert!(
            error.contains("shape_half_size must be a finite number above 0"),
            "{value}: {error}"
        );
    }
}

#[test]
fn the_spawn_and_update_commands_set_the_shape_half_size_and_refuse_a_value_that_is_not_above_0() {
    use phi_scene::{apply_scene_command, SceneCommand, SceneCommandResult};

    let mut app = App::new();
    app.add_plugin(ScenePlugin);
    let spawn = |world: &mut phi_core::World, half_size: f32| {
        let args =
            serde_json::from_value(json!({ "shape": "circle", "shape_half_size": half_size }))
                .unwrap();
        apply_scene_command(world, SceneCommand::SpawnEntity(args))
    };
    let Ok(SceneCommandResult::Spawned { id }) = spawn(&mut app.world, 0.5) else {
        panic!("the spawn failed");
    };
    let entity = phi_core::Entity::from_u64(id);
    let half_size = |app: &App| {
        app.world
            .get_component::<Sprite2D>(entity)
            .unwrap()
            .shape_half_size
    };
    assert_eq!(half_size(&app), 0.5);
    let update = |world: &mut phi_core::World, half_size: f32| {
        let args = serde_json::from_value(
            json!({ "id": id, "shape_half_size": half_size, "emissive": 4.0 }),
        )
        .unwrap();
        apply_scene_command(world, SceneCommand::UpdateEntity(args))
    };
    update(&mut app.world, 2.0).unwrap();
    assert_eq!(half_size(&app), 2.0);

    for value in [0.0, -1.0] {
        let error = update(&mut app.world, value).unwrap_err().to_string();
        assert!(error.contains("shape_half_size"), "{value}: {error}");
        let error = spawn(&mut app.world, value).unwrap_err().to_string();
        assert!(error.contains("shape_half_size"), "{value}: {error}");
    }
    let sprite = app.world.get_component::<Sprite2D>(entity).unwrap();
    assert_eq!((sprite.shape_half_size, sprite.emissive), (2.0, 4.0));
}
