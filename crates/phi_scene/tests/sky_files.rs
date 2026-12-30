use std::time::Duration;

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::App;
use phi_scene::{
    export_scene, load_scene_into_world, GameMaterial, GameMaterialLoader, MaterialFile,
    MaterialKind, MaterialShaderUse, PrefabLibrary, SceneDocument, SceneError, ScenePlugin,
    ScenePrepareError,
};
use serde_json::{json, Value};

const SKY: &str = "assets/materials/space-sky.mat";
const SHADER: &str = "assets/shaders/space.wesl";
const SOURCE: &str = "fn sky(input: SkyInput) -> vec3<f32> { return vec3<f32>(0.0); }";

fn reader(sky: &Value) -> MemoryReader {
    let reader = MemoryReader::default();
    reader.insert(SKY, sky.to_string().into_bytes()).unwrap();
    reader.insert(SHADER, SOURCE.as_bytes().to_vec()).unwrap();
    reader
}

fn app(reader: MemoryReader) -> App {
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin);
    app
}

fn ready_app(reader: MemoryReader, paths: &[&str]) -> App {
    let mut app = app(reader);
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let paths: Vec<_> = paths
        .iter()
        .map(|path| AssetPath::new(path).unwrap())
        .collect();
    server.hold(paths.clone());
    server.wait_ready(&paths, Duration::from_secs(2)).unwrap();
    app
}

fn sky_material() -> Value {
    json!({"kind": "sky", "shader": SHADER, "params": {"starDensity": 1.0}})
}

#[test]
fn a_sky_material_file_loads_with_the_sky_kind() {
    let mut app = app(reader(&sky_material()));
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let handle = server.load::<GameMaterial>(SKY).unwrap();
    let loaded = server.wait_ready(&[AssetPath::new(SKY).unwrap()], Duration::from_secs(2));
    assert!(loaded.is_ok(), "{loaded:?}");
    let materials = server.assets::<GameMaterial>();
    let material = materials.get(handle).unwrap();
    assert_eq!(material.kind(), MaterialKind::Sky);
    assert_eq!(material.shader().path().to_string(), SHADER);
}

#[test]
fn a_sky_material_refuses_stage_and_passes() {
    for (field, value, expected) in [
        (
            "stage",
            json!("after-tonemap"),
            "only a screen material can set stage",
        ),
        (
            "passes",
            json!([{"shader": SHADER}]),
            "only a mesh material can set passes",
        ),
    ] {
        let mut sky = sky_material();
        sky[field] = value;
        let mut app = app(reader(&sky));
        let server = app.world.get_resource_mut::<AssetServer>().unwrap();
        server.load::<GameMaterial>(SKY).unwrap();
        let error = server
            .wait_ready(&[AssetPath::new(SKY).unwrap()], Duration::from_secs(2))
            .map_err(|error| error.to_string());
        let error = error.expect_err(field);
        assert!(error.contains(SKY), "{error}");
        assert!(error.contains(expected), "{error}");
    }
}

#[test]
fn a_material_parse_error_gives_the_json_path_of_the_field() {
    let mut sky = sky_material();
    sky["kind"] = json!("skye");
    let mut app = app(reader(&sky));
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.load::<GameMaterial>(SKY).unwrap();
    let error = server
        .wait_ready(&[AssetPath::new(SKY).unwrap()], Duration::from_secs(2))
        .map_err(|error| error.to_string())
        .expect_err("an unknown kind");
    assert!(
        error.contains(&format!(
            "{SKY}: the file is not a valid Material: kind: unknown variant `skye`"
        )),
        "{error}"
    );
}

#[test]
fn a_sky_material_names_its_shader_as_a_sky_shader() {
    let path = AssetPath::new(SKY).unwrap();
    let uses: Vec<_> = GameMaterialLoader::shaders(sky_material().to_string().as_bytes(), &path)
        .unwrap()
        .collect();
    assert_eq!(
        uses,
        [(AssetPath::new(SHADER).unwrap(), MaterialShaderUse::Sky)]
    );
}

#[test]
fn a_mesh_that_names_a_sky_material_gives_expected_mesh_with_its_path() {
    let mut material = serde_json::to_value(MaterialFile::default()).unwrap();
    material["file"] = json!(SKY);
    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 21,
        "entities": [{"mesh3d": {"shape": "cube", "material": material, "visible": true}}]
    }))
    .unwrap();
    let mut app = ready_app(reader(&sky_material()), &[SKY]);
    let old = app.world.spawn();
    let error = load_scene_into_world(&mut app.world, &scene).unwrap_err();
    let message = error.to_string();
    assert!(
        matches!(&error, ScenePrepareError::Assets(SceneError::ExpectedMesh { path, .. }) if path == SKY),
        "{message}"
    );
    assert!(
        message.contains(&format!(
            r#"entities[0].mesh3d.material.file: {SKY} is a sky material. A mesh needs a material with "kind": "mesh"."#
        )),
        "{message}"
    );
    assert!(app.world.is_alive(old));
}

#[test]
fn export_keeps_a_sky_material_and_leaves_out_the_gradient() {
    let material_sky = json!({"material": SKY, "params": {"starDensity": 1.2}});
    for (sky, exported) in [
        (material_sky.clone(), Some(material_sky)),
        (json!("gradient"), None),
    ] {
        let scene = serde_json::from_value::<SceneDocument>(json!({
            "version": 21,
            "environment": {"sky": sky, "fog_density": 0.5}
        }));
        let scene = scene.map_err(|error| error.to_string());
        assert!(scene.is_ok(), "{scene:?}");
        let mut app = ready_app(reader(&sky_material()), &[SKY]);
        load_scene_into_world(&mut app.world, &scene.unwrap()).unwrap();
        let file = serde_json::to_value(export_scene(&app.world).unwrap()).unwrap();
        assert_eq!(file["environment"].get("sky"), exported.as_ref());
        assert_eq!(file["environment"]["fog_density"], 0.5);
        assert_eq!(file["version"], phi_scene::SCENE_VERSION);
    }
}

#[test]
fn a_mesh_material_as_the_sky_gives_an_error_with_its_path() {
    const STONE: &str = "assets/materials/stone.mat";
    let reader = reader(&sky_material());
    reader
        .insert(
            STONE,
            json!({"kind": "mesh", "shader": SHADER})
                .to_string()
                .into_bytes(),
        )
        .unwrap();
    let mut app = ready_app(reader, &[SKY, STONE]);
    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 21,
        "environment": {"sky": {"material": STONE}}
    }))
    .unwrap();
    let old = app.world.spawn();
    let error = load_scene_into_world(&mut app.world, &scene).unwrap_err();
    assert!(
        matches!(&error, ScenePrepareError::Assets(SceneError::ExpectedSky { path, .. }) if path == STONE),
        "{error}"
    );
    let error = error.to_string();
    assert!(
        error.contains(&format!(
            r#"environment.sky: {STONE} is a mesh material. The sky needs a material with "kind": "sky"."#
        )),
        "{error}"
    );
    assert!(app.world.is_alive(old));
}

#[test]
fn the_scene_load_waits_for_the_sky_material_and_its_images() {
    const STARS: &str = "assets/images/stars.png";
    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 21,
        "environment": {"sky": {"material": SKY, "params": {"stars": STARS}}}
    }))
    .unwrap();
    assert_eq!(
        scene
            .asset_paths(
                &PrefabLibrary::default(),
                &phi_scene::CollisionLayerNames::default()
            )
            .unwrap(),
        [SKY, STARS]
            .into_iter()
            .map(|path| AssetPath::new(path).unwrap())
            .collect()
    );
    let mut app = app(reader(&sky_material()));
    let old = app.world.spawn();
    assert!(matches!(
        load_scene_into_world(&mut app.world, &scene),
        Err(ScenePrepareError::Assets(SceneError::AssetNotReady(_)))
    ));
    assert!(app.world.is_alive(old));
}

#[test]
fn a_sky_material_as_a_screen_effect_gives_expected_screen_with_its_path() {
    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 21,
        "environment": {"screen_effects": [SKY]}
    }))
    .unwrap();
    let mut app = ready_app(reader(&sky_material()), &[SKY]);
    let error = load_scene_into_world(&mut app.world, &scene).unwrap_err();
    let message = error.to_string();
    assert!(
        matches!(&error, ScenePrepareError::Assets(SceneError::ExpectedScreen { path, .. }) if path == SKY),
        "{message}"
    );
    assert!(
        message.contains(&format!(
            r#"{SKY} is a sky material. A screen effect needs a material with "kind": "screen"."#
        )),
        "{message}"
    );
}

#[test]
fn export_keeps_a_sky_image_param_and_a_sky_with_no_params() {
    const STARS: &str = "assets/images/stars.png";
    let reader = reader(&sky_material());
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(image::RgbaImage::from_pixel(
        1,
        1,
        image::Rgba([9, 26, 54, 255]),
    ))
    .write_to(&mut bytes, image::ImageFormat::Png)
    .unwrap();
    reader.insert(STARS, bytes.into_inner()).unwrap();
    for sky in [
        json!({"material": SKY, "params": {"stars": STARS}}),
        json!({"material": SKY}),
    ] {
        let scene: SceneDocument = serde_json::from_value(json!({
            "version": 21,
            "environment": {"sky": sky}
        }))
        .unwrap();
        let mut app = ready_app(reader.clone(), &[SKY, STARS]);
        load_scene_into_world(&mut app.world, &scene).unwrap();
        let file = serde_json::to_value(export_scene(&app.world).unwrap()).unwrap();
        assert_eq!(file["environment"]["sky"], sky);
    }
}

#[test]
fn a_bad_sky_value_gives_an_error_at_environment_sky() {
    for sky in [
        json!(4),
        json!("gradiant"),
        json!({"material": SKY, "parms": {}}),
    ] {
        let error = serde_json::from_value::<SceneDocument>(json!({
            "version": 21,
            "environment": {"sky": sky}
        }))
        .unwrap_err()
        .to_string();
        assert!(error.starts_with("environment.sky"), "{error}");
    }
}

#[test]
fn a_sky_material_on_a_prefab_mesh_or_as_the_default_gives_the_field() {
    const PREFAB: &str = "prefabs/sky.pfb";
    let mut material = serde_json::to_value(MaterialFile::default()).unwrap();
    material["file"] = json!(SKY);
    let prefab: phi_scene::PrefabDocument = serde_json::from_value(json!({
        "version": 21,
        "root": {"mesh3d": {"shape": "cube", "material": material, "visible": true}}
    }))
    .unwrap();
    let scene: SceneDocument =
        serde_json::from_value(json!({"version": 21, "entities": [{"prefab": PREFAB}]})).unwrap();
    let mut app = ready_app(reader(&sky_material()), &[SKY]);
    app.insert_resource(
        PrefabLibrary::new(std::collections::BTreeMap::from([(
            PREFAB.to_owned(),
            prefab,
        )]))
        .unwrap(),
    );
    let error = load_scene_into_world(&mut app.world, &scene)
        .unwrap_err()
        .to_string();
    assert!(
        error.contains(&format!(
            r#"prefab {PREFAB} node[0].mesh3d.material.file: {SKY} is a sky material."#
        )),
        "{error}"
    );

    let scene: SceneDocument = serde_json::from_value(json!({
        "version": 21,
        "entities": [{"mesh3d": {"shape": "cube", "material": MaterialFile::default(), "visible": true}}]
    }))
    .unwrap();
    let mut app = ready_app(reader(&sky_material()), &[SKY]);
    let sky = app
        .world
        .get_resource_mut::<AssetServer>()
        .unwrap()
        .load::<GameMaterial>(SKY)
        .unwrap();
    app.insert_resource(phi_scene::DefaultMaterial(sky));
    let error = load_scene_into_world(&mut app.world, &scene)
        .unwrap_err()
        .to_string();
    assert!(
        error.contains(&format!(
            r#"render.default_material: {SKY} is a sky material."#
        )),
        "{error}"
    );
}
