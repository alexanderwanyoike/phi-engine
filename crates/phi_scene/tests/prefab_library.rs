use std::collections::BTreeMap;

use phi_scene::{PrefabLibrary, PrefabLibraryError};

#[test]
fn a_prefab_is_found_by_its_normalized_project_path() {
    let document = serde_json::from_str(r#"{"version":4,"root":{"name":"Room"}}"#).unwrap();
    let library = PrefabLibrary::new(BTreeMap::from([(
        "prefabs/rooms/room.pfb".into(),
        document,
    )]))
    .unwrap();
    let prefab = library.get("prefabs//rooms/room.pfb").unwrap();
    assert_eq!(
        prefab.root().as_entity().unwrap().name.as_deref(),
        Some("Room")
    );
}

#[test]
fn a_bad_path_is_distinct_from_a_missing_prefab() {
    let library = PrefabLibrary::default();
    for path in ["../room.pfb", "/prefabs/room.pfb", "prefabs/../room.pfb"] {
        let error = library.get(path).unwrap_err();
        assert!(
            matches!(error, PrefabLibraryError::NotInProject(_)),
            "{error}"
        );
    }
    let path = "prefabs/missing.pfb";
    let error = library.get(path).unwrap_err();
    assert!(
        matches!(error, PrefabLibraryError::Missing(ref name) if name == path),
        "{error}"
    );
}

#[test]
fn supplied_prefab_paths_are_normalized_before_lookup() {
    let document = serde_json::from_str(r#"{"version":4,"root":{"name":"Room"}}"#).unwrap();
    let library =
        PrefabLibrary::new(BTreeMap::from([("prefabs//room.pfb".into(), document)])).unwrap();
    assert_eq!(
        library
            .get("prefabs/room.pfb")
            .unwrap()
            .root()
            .as_entity()
            .unwrap()
            .name
            .as_deref(),
        Some("Room")
    );
}
