use std::collections::BTreeMap;
use std::path::Path;

use phi_engine::{LoadedProject, ProjectError};
use phi_scene::MaterialFile;
use phi_script::ScriptSource;
use serde_json::{json, Value};

fn material(target: &str) -> Value {
    let mut material = serde_json::to_value(MaterialFile::default()).unwrap();
    material["emissive_texture"] = json!({"render_texture": target});
    material
}

fn panel(target: &str) -> Value {
    json!({
        "name": "Panel", "mesh3d": {"shape": "cube", "material": material(target), "visible": true}
    })
}

fn load(scene: Value, prefab: Value) -> Result<LoadedProject, ProjectError> {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/scene_change/scripts/index.ts");
    LoadedProject::from_sources(
        "[project]\nname = 'Views'\n[render_textures.map]\nsize = [64, 64]\n",
        [("scenes/main.scn".to_owned(), scene.to_string())].into(),
        [("prefabs/panel.pfb".to_owned(), prefab.to_string())].into(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
}

#[test]
fn unknown_material_links_name_the_scene_or_prefab_and_entity() {
    let errors = [
        load(
            json!({"version":19,"entities":[panel("missing")]}),
            json!({"version":19,"root":panel("map")}),
        )
        .unwrap_err()
        .to_string(),
        load(
            json!({"version":19}),
            json!({"version":19,"root":panel("missing")}),
        )
        .unwrap_err()
        .to_string(),
    ];
    for (error, path) in errors.iter().zip(["scenes/main.scn", "prefabs/panel.pfb"]) {
        for word in [path, "Panel", "emissive_texture", "missing", "map"] {
            assert!(error.contains(word), "{word:?} missing from {error}");
        }
    }
}

#[test]
fn a_prefab_material_override_checks_the_render_texture_name_before_project_load() {
    let scene = json!({"version":19,"entities":[{
        "prefab":"prefabs/panel.pfb", "props":{"Mesh3D":{"material":material("missing")}}
    }]});
    let prefab = json!({"version":19,"root":panel("map")});
    let error = load(scene, prefab).unwrap_err().to_string();
    for word in [
        "scenes/main.scn",
        "prefabs/panel.pfb",
        "Panel",
        "emissive_texture",
        "missing",
        "map",
    ] {
        assert!(error.contains(word), "{word:?} missing from {error}");
    }
}

#[test]
fn feedback_reports_the_camera_target_and_entity_path_once() {
    use std::io::{self, Write};
    use std::sync::{Arc, Mutex};

    use phi_render::{FrameDesc, RenderLevel};
    use phi_render_wgpu::HeadlessRenderer;

    struct Log(Arc<Mutex<Vec<u8>>>);
    impl Write for Log {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().write(bytes)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let transform = |position: [f32; 3]| json!({"position": position, "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]});
    let mut screen = panel("map");
    screen["transform3d"] = transform([0.0; 3]);
    let scene = json!({"version":19,"entities":[
        {"name":"PortalCamera", "transform3d":transform([0.0, 0.0, 4.0]), "texture_camera3d":{"target":"map"}},
        {"name":"Portal", "transform3d":transform([0.0; 3]), "children":[screen]}
    ]});
    let project = load(scene, json!({"version":19,"root":panel("map")})).unwrap();
    let app = project.build_app(true).unwrap();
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
    tracing::subscriber::with_default(subscriber, || {
        for _ in 0..3 {
            renderer.render_to_rgba8(&frame, None).unwrap();
        }
        let mut inactive = frame.clone();
        inactive.views.clear();
        renderer.render_to_rgba8(&inactive, None).unwrap();
        renderer.render_to_rgba8(&frame, None).unwrap();
    });
    let message = String::from_utf8(log.lock().unwrap().clone()).unwrap();
    let expected = "Texture camera \"PortalCamera\" draws into render texture \"map\" and also sees \"Portal/Panel\", which shows it. Put \"Portal/Panel\" on a view layer that the camera does not draw.";
    assert_eq!(message.matches(expected).count(), 1, "{message}");
}
