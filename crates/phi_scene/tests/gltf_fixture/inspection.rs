#[path = "animation.rs"]
mod animation;
#[path = "skinned_mesh.rs"]
mod skin;

use serde_json::{json, Value};

pub fn model_with_inspect_warnings() -> (Value, Vec<u8>) {
    let (mut root, mut bin) = skin::skinned_mesh();
    root["nodes"][2]["scale"] = json!([0.01, 0.01, 0.01]);
    root["nodes"][1]["name"] = json!("Root");
    let second_skin = root["skins"][0].clone();
    root["skins"].as_array_mut().unwrap().push(second_skin);

    let weight_offset = root["bufferViews"][4]["byteOffset"].as_u64().unwrap() as usize;
    bin[weight_offset..weight_offset + 4].copy_from_slice(&0.5_f32.to_le_bytes());
    let clip = animation::add_animation(&mut root, None);
    animation::add_track(
        &mut root,
        &mut bin,
        clip,
        animation::Track {
            node: 3,
            property: "translation",
            interpolation: "STEP",
            times: &[0.0, 1.0 / 30.0, 2.0 / 30.0, 3.0 / 30.0],
            values: &[
                [0.0, 0.0, 0.0],
                [100.0, 0.0, 0.0],
                [200.0, 0.0, 0.0],
                [280.0, 0.0, 0.0],
            ],
        },
    );
    (root, bin)
}
