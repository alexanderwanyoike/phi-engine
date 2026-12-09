use std::collections::BTreeMap;

use phi_engine::{LoadedProject, ProjectError};
use phi_script::ScriptSource;

#[test]
fn project_load_names_a_missing_prefab_in_a_scene_that_is_not_the_entry() {
    let manifest = r#"
        [project]
        name = "Prefab test"
        entry_scene = "scenes/main.scn"
        scripts_entry = "scripts/main.ts"
    "#;
    let scenes = BTreeMap::from([
        ("scenes/main.scn".into(), r#"{"version":8}"#.into()),
        (
            "scenes/room.scn".into(),
            r#"{
            "version":8,
            "entities":[{"children":[{"prefab":"prefabs/door.pfb"}]}]
        }"#
            .into(),
        ),
    ]);
    let error = LoadedProject::from_sources(
        manifest,
        scenes,
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched("scripts/main.ts".into()),
    )
    .unwrap_err();

    assert!(
        matches!(error, ProjectError::MissingPrefab { scene, prefab }
        if scene == "scenes/room.scn" && prefab == "prefabs/door.pfb")
    );
}
