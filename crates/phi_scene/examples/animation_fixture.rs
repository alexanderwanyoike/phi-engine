#[path = "../tests/gltf_fixture/animation.rs"]
mod animation;
#[path = "../tests/gltf_fixture/glb.rs"]
mod glb;
#[path = "../tests/gltf_fixture/skinned_mesh.rs"]
mod skin;

use glam::Quat;
use serde_json::json;

fn main() -> std::io::Result<()> {
    let path = std::env::args_os().nth(1).ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, "give the output GLB path")
    })?;
    let (mut root, mut bin) = skin::skinned_mesh();
    root["materials"] = json!([{
        "name": "Green",
        "pbrMetallicRoughness": {"baseColorFactor": [0.1, 0.8, 0.3, 1.0], "metallicFactor": 0.0},
        "emissiveFactor": [0.1, 0.8, 0.3],
        "doubleSided": true
    }]);
    root["meshes"][0]["primitives"][0]["material"] = json!(0);
    let bend = animation::add_animation(&mut root, Some("Bend"));
    animation::add_track(
        &mut root,
        &mut bin,
        bend,
        animation::Track {
            node: 1,
            property: "rotation",
            interpolation: "LINEAR",
            times: &[0.0, 1.0],
            values: &[
                Quat::IDENTITY.to_array(),
                Quat::from_rotation_z(std::f32::consts::FRAC_PI_2).to_array(),
            ],
        },
    );
    std::fs::write(path, glb::glb(root, bin))
}
