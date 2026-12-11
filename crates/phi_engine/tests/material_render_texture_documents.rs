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
