#[path = "clip_only.rs"]
mod clip_only;
#[path = "animation.rs"]
mod tracks;

use serde_json::Value;

pub fn model_with_clip_names(names: &[Option<&str>]) -> (Value, Vec<u8>) {
    let (mut root, mut bytes) = clip_only::clip_only();
    for &name in names {
        let clip = tracks::add_animation(&mut root, name);
        tracks::add_track(
            &mut root,
            &mut bytes,
            clip,
            tracks::Track {
                node: 0,
                property: "translation",
                interpolation: "LINEAR",
                times: &[0.0, 1.0],
                values: &[[0.0, 1.0, 0.0], [1.0, 1.0, 0.0]],
            },
        );
    }
    (root, bytes)
}
