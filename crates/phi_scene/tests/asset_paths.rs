use std::collections::BTreeMap;

use phi_scene::{CollisionLayerNames, PrefabDocument, PrefabLibrary, SceneDocument};

#[test]
fn a_scene_collects_asset_paths_from_its_prefabs() {
    let prefab: PrefabDocument = serde_json::from_str(
        r#"{"version":8,"root":{"name":"root","children":[{"name":"child"}]}}"#,
    )
    .unwrap();
    assert!(prefab.asset_paths().is_empty());
    let library =
        PrefabLibrary::new(BTreeMap::from([("prefabs/test.pfb".into(), prefab)])).unwrap();
    let scene: SceneDocument = serde_json::from_str(
        r#"{"version":8,"entities":[{"name":"root","children":[{"prefab":"prefabs/test.pfb"}]}]}"#,
    )
    .unwrap();
    assert!(scene
        .asset_paths(&library, &CollisionLayerNames::default())
        .unwrap()
        .is_empty());
    assert!(scene
        .asset_paths(&PrefabLibrary::default(), &CollisionLayerNames::default())
        .is_err());
}

#[test]
fn the_asset_paths_of_a_scene_check_the_collision_layers_of_its_prefabs() {
    let prefab: PrefabDocument = serde_json::from_str(
        r#"{"version":8,"root":{"name":"root","collider2d":{"layers":["props"]}}}"#,
    )
    .unwrap();
    let library =
        PrefabLibrary::new(BTreeMap::from([("prefabs/crate.pfb".into(), prefab)])).unwrap();
    let scene: SceneDocument =
        serde_json::from_str(r#"{"version":8,"entities":[{"prefab":"prefabs/crate.pfb"}]}"#)
            .unwrap();

    let error = scene
        .asset_paths(&library, &CollisionLayerNames::default())
        .unwrap_err()
        .to_string();

    assert!(error.contains("prefabs/crate.pfb"), "{error}");
    assert!(error.contains("props"), "{error}");
    let layers = CollisionLayerNames::new(vec!["default".into(), "props".into()]).unwrap();
    assert!(scene.asset_paths(&library, &layers).unwrap().is_empty());
}
