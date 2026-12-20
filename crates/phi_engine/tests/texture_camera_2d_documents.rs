use std::collections::BTreeMap;
use std::path::Path;

use phi_engine::{LoadedProject, ProjectError};
use phi_script::ScriptSource;
use serde_json::{json, Value};

fn load(scene: Value, prefabs: BTreeMap<String, String>) -> Result<LoadedProject, ProjectError> {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/scene_change/scripts/index.ts");
    LoadedProject::from_sources(
        "[project]\nname = 'Views'\n[render]\nview_layers = ['icons']\n[render_textures.map]\nsize = [64, 64]\n",
        [("scenes/main.scn".to_owned(), scene.to_string())].into(),
        prefabs,
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
}

fn camera(target: &str) -> Value {
    json!({
        "name": "Map camera",
        "transform2d": {"position":[2,3], "rotation":0,"scale":[1,1],"z":0},
        "texture_camera2d": {"target":target,"order":-2,"half_height":4.0,"clear_color":{"r":0.5,"g":0.25,"b":0.125,"a":1.0},"layers":["icons"]}
    })
}

#[test]
fn scene_and_prefab_2d_texture_cameras_keep_their_named_fields() {
    let entity = camera("map");
    let prefab = json!({"version":19,"root":entity.clone()});
    let doc = json!({"version":19,"entities":[entity,{"prefab":"prefabs/map.pfb"},{"name":"Default camera","texture_camera2d":{"target":"map"}}]});
    let app = load(
        doc,
        [("prefabs/map.pfb".to_owned(), prefab.to_string())].into(),
    )
    .unwrap()
    .build_app(true)
    .unwrap();
    let exported = serde_json::to_value(phi_scene::export_scene(&app.world).unwrap()).unwrap();
    let cameras: Vec<_> = exported["entities"]
        .as_array()
        .unwrap()
        .iter()
        .map(|node| &node["texture_camera2d"])
        .collect();
    for camera in &cameras[..2] {
        assert_eq!(camera["target"], "map");
        assert_eq!(camera["order"], -2);
        assert_eq!(camera["active"], true);
        assert_eq!(camera["half_height"], 4.0);
        assert_eq!(camera["layers"], json!(["icons"]));
        assert_eq!(
            camera["clear"],
            json!({"color": {"r": 0.5, "g": 0.25, "b": 0.125, "a": 1.0}})
        );
    }
    assert_eq!(cameras[2]["half_height"], 12.0);
    assert_eq!(
        cameras[2]["clear"],
        serde_json::to_value(phi_scene::Camera2D::default().clear).unwrap()
    );
    assert!(cameras[2].get("layers").is_none());
}

#[test]
fn bad_2d_camera_names_and_projection_give_file_entity_and_field_errors() {
    for (field, value, expected) in [
        ("target", json!("missing"), "map"),
        ("layers", json!(["missing"]), "icons"),
        ("half_height", json!(0), "above 0"),
    ] {
        let mut node = camera("map");
        node["texture_camera2d"][field] = value;
        let scene_error = load(
            json!({"version":19,"entities":[node.clone()]}),
            BTreeMap::new(),
        )
        .unwrap_err()
        .to_string();
        let prefab_error = load(
            json!({"version":19}),
            [(
                "prefabs/map.pfb".to_owned(),
                json!({"version":19,"root":node}).to_string(),
            )]
            .into(),
        )
        .unwrap_err()
        .to_string();
        for (error, path) in [
            (scene_error, "scenes/main.scn"),
            (prefab_error, "prefabs/map.pfb"),
        ] {
            for part in [path, "Map camera", "texture_camera2d", expected] {
                assert!(error.contains(part), "{part:?} missing from {error}");
            }
        }
    }
}

#[test]
fn a_sprite_feedback_error_has_the_names_and_only_reports_a_drawn_layer_once() {
    use std::io::{self, Write};
    use std::sync::{Arc, Mutex};

    use phi_render::{FrameDesc, RenderLevel, ViewCamera};
    use phi_render_wgpu::HeadlessRenderer;
    use phi_scene::LayerMask;

    struct Log(Arc<Mutex<Vec<u8>>>);
    impl Write for Log {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().write(bytes)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let transform = json!({"position":[0,0],"rotation":0,"scale":[1,1],"z":0});
    let scene = json!({"version":19,"entities":[
        camera("map"),
        {"name":"Display", "transform2d":transform, "children":[{
            "name":"Panel", "transform2d":transform,
            "sprite2d":{"color":phi_core::Color::WHITE,"emissive":1.0,"shape":"quad",
            "visible":true,"image":{"render_texture":"map"}}
        }]}
    ]});
    let app = load(scene, BTreeMap::new())
        .unwrap()
        .build_app(true)
        .unwrap();
    let frame = FrameDesc::extract(&app.world);
    let mut renderer =
        HeadlessRenderer::new_with_level(64, 64, Some(RenderLevel::Standard)).unwrap();
    let log = Arc::new(Mutex::new(Vec::new()));
    let output = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(move || Log(output.clone()))
        .finish();
    let expected = "Texture camera \"Map camera\" draws into render texture \"map\" and also sees \"Display/Panel\", which shows it. Put \"Display/Panel\" on a view layer that the camera does not draw.";
    tracing::subscriber::with_default(subscriber, || {
        renderer.render_to_rgba8(&frame, None).unwrap();
        assert!(!String::from_utf8_lossy(&log.lock().unwrap()).contains(expected));
        let mut visible = frame.clone();
        let ViewCamera::TwoD(ref mut camera) = visible.views[0].camera else {
            panic!("expected a 2D camera");
        };
        camera.layer_mask = LayerMask::ALL;
        for _ in 0..3 {
            renderer.render_to_rgba8(&visible, None).unwrap();
        }
        let mut inactive = frame.clone();
        inactive.views.clear();
        renderer.render_to_rgba8(&inactive, None).unwrap();
        renderer.render_to_rgba8(&visible, None).unwrap();
    });
    let messages = String::from_utf8(log.lock().unwrap().clone()).unwrap();
    assert_eq!(messages.matches(expected).count(), 1, "{messages}");
}
