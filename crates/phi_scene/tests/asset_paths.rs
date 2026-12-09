use std::collections::BTreeMap;

use phi_scene::{PrefabDocument, PrefabLibrary, SceneDocument};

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
    assert!(scene.asset_paths(&library).unwrap().is_empty());
    assert!(scene.asset_paths(&PrefabLibrary::default()).is_err());
}
