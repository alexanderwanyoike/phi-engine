//! The `cloth` list of a physics rig: its checks with the loaded model, the version and export.

#[path = "gltf_fixture/cloth_character.rs"]
mod cloth_character;

use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_scene::{AnimationClip, GltfLoader, Model};

use cloth_character::{cloth_character, tail_bones, TAIL_COLUMNS, TAIL_ROWS};

const MODEL: &str = "assets/models/cloth.glb";

fn server() -> AssetServer {
    let reader = MemoryReader::default();
    reader.insert(MODEL, cloth_character()).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    server
}

#[test]
fn the_test_model_has_two_tails_below_the_neck_and_four_clips() {
    let mut server = server();
    let handle = server.load::<Model>(MODEL).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    let models = server.assets::<Model>();
    let model = models.get(handle).unwrap();
    let names: Vec<&str> = model.clips.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["idle", "walk", "turn", "jump"]);
    let neck = model.nodes().iter().position(|node| node.name == "Neck");
    for tail in ['A', 'B'] {
        let bones = tail_bones(tail);
        assert_eq!(bones.len(), TAIL_ROWS * TAIL_COLUMNS);
        for bone in bones {
            let node = model.nodes().iter().find(|node| node.name == bone).unwrap();
            assert_eq!(node.parent, neck, "{bone}");
        }
    }
    let clips: Vec<_> = model
        .clips
        .iter()
        .map(|(_, path)| path.to_string())
        .collect();
    drop(models);
    let lengths: Vec<f32> = clips
        .iter()
        .map(|clip| {
            let handle = server.load::<AnimationClip>(clip.as_str()).unwrap();
            server.poll();
            server.assets::<AnimationClip>().get(handle).unwrap().length
        })
        .collect();
    assert_eq!(lengths, [1.0, 1.0, 0.5, 0.8]);
}
