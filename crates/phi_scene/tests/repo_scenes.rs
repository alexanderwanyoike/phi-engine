//! The scenes in the repository use the current scene version, so that they show the current
//! fields to the people who copy them.

use std::path::Path;

use phi_scene::SceneDocument;

const SCENES: [&str; 4] = [
    "examples/material_gallery/scenes/gallery-2d.scn",
    "examples/neon_survivors/scenes/main.scn",
    "examples/particle_gallery/scenes/gallery-2d.scn",
    "templates/2d/scenes/main.scn",
];

#[test]
fn the_repo_2d_scenes_are_at_the_current_version_and_load() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for scene in SCENES {
        let text = std::fs::read_to_string(root.join(scene)).unwrap();
        let file: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(file["version"], phi_scene::SCENE_VERSION, "{scene}");
        let document = serde_json::from_str::<SceneDocument>(&text);
        assert!(document.is_ok(), "{scene}: {:?}", document.err());
    }
}
