use std::{collections::BTreeMap, path::Path};

use phi_engine::LoadedProject;
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::json;

#[test]
fn a_misspelt_scene_prop_names_the_file_entity_component_and_nearest_field() {
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../phi_script/tests/fixtures/reserved_component_props/index.ts");
    let mut app = LoadedProject::from_sources(
        "[project]\nname = 'Component props'\nentry_scene = 'scenes/typo.scn'\n",
        BTreeMap::from([("scenes/typo.scn".to_owned(), json!({
            "version": 16,
            "entities": [{"name":"Player","scripts":[{"component":"Target","props":{"speeed":7}}]}]
        }).to_string())]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts)
    ).unwrap().build_app(true).unwrap();
    app.tick(1.0 / 60.0);
    let error = app
        .world
        .get_resource::<ScriptRuntime>()
        .unwrap()
        .first_error()
        .expect("an unknown field must give a script error");
    for word in [
        "scenes/typo.scn",
        "Player",
        "Target",
        "speeed",
        "Did you mean 'speed'?",
    ] {
        assert!(error.contains(word), "{error}");
    }
}

#[test]
fn a_prefab_prop_error_names_its_path_on_spawn() {
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../phi_script/tests/fixtures/reserved_component_props/index.ts");
    let mut app = LoadedProject::from_sources(
        "[project]\nname = 'Component props'\n",
        BTreeMap::from([("scenes/main.scn".to_owned(), json!({
            "version":16,
            "entities":[{"name":"Spawner","scripts":[{"component":"AttachReserved","props":{"operation":"prefabUnknown"}}]}]
        }).to_string())]),
        BTreeMap::from([("prefabs/typo.pfb".to_owned(),json!({
            "version":16,
            "root":{"name":"Prefab target","scripts":[{"component":"Target","props":{"speeed":7}}]}
        }).to_string())]),
        BTreeMap::new(), ScriptSource::Watched(scripts)
    ).unwrap().build_app(true).unwrap();
    app.tick(1.0 / 60.0);
    let error = app
        .world
        .get_resource::<ScriptRuntime>()
        .unwrap()
        .first_error()
        .expect("the prefab prop must fail");
    for word in [
        "scenes/main.scn",
        "prefabs/typo.pfb",
        "Prefab target",
        "Target",
        "speeed",
        "Did you mean 'speed'?",
    ] {
        assert!(error.contains(word), "{error}");
    }
}

#[test]
fn after_a_scene_change_the_prop_error_names_the_new_file() {
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../phi_script/tests/fixtures/reserved_component_props/index.ts");
    let mut app = LoadedProject::from_sources(
        "[project]\nname = 'Component props'\n",
        BTreeMap::from([
            ("scenes/main.scn".to_owned(), json!({
                "version":16,
                "entities":[{"name":"Switch","scripts":[{"component":"AttachReserved","props":{"operation":"nextScene"}}]}]
            }).to_string()),
            ("scenes/after.scn".to_owned(), json!({
                "version":16,
                "entities":[{"name":"Player","scripts":[{"component":"Target","props":{"speeed":7}}]}]
            }).to_string()),
        ]),
        BTreeMap::new(), BTreeMap::new(), ScriptSource::Watched(scripts)
    ).unwrap().build_app(true).unwrap();
    app.step_frames(2, 1.0 / 60.0);
    let error = app
        .world
        .get_resource::<ScriptRuntime>()
        .unwrap()
        .first_error()
        .unwrap();
    assert!(error.starts_with("scenes/after.scn:"), "{error}");
    assert!(error.contains("speeed"), "{error}");
}

#[test]
fn cleanup_prop_errors_keep_the_source_scene_path() {
    let scripts = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../phi_script/tests/fixtures/reserved_component_props/index.ts");
    for operation in ["destroy", "change"] {
        let mut app = LoadedProject::from_sources(
            "[project]\nname = 'Component props'\n",
            BTreeMap::from([
                ("scenes/main.scn".to_owned(), json!({
                    "version":16,
                    "entities":[{"name":"Player","scripts":[{"component":"CleanupProps","props":{"operation":operation}}]}]
                }).to_string()),
                ("scenes/after.scn".to_owned(), json!({"version":16, "entities":[]}).to_string()),
            ]),
            BTreeMap::new(), BTreeMap::new(), ScriptSource::Watched(scripts.clone())
        ).unwrap().build_app(true).unwrap();
        app.step_frames(2, 1.0 / 60.0);
        let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
        assert_eq!(
            runtime.first_error(),
            None,
            "cleanup must not stop the scripts"
        );
        let error = runtime.last_error().expect("cleanup prop error");
        assert!(
            error.starts_with("scenes/main.scn:"),
            "{operation}: {error}"
        );
        for term in ["Player", "Target", "speeed", "Did you mean 'speed'?"] {
            assert!(error.contains(term), "{error}");
        }
    }
}
