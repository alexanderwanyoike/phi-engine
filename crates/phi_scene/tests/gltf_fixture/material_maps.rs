use image::{codecs::png::PngEncoder, ExtendedColorType, ImageEncoder};
use serde_json::{json, Value};

pub fn view(bin: &mut Vec<u8>, bytes: impl IntoIterator<Item = u8>) -> Value {
    while !bin.len().is_multiple_of(4) {
        bin.push(0);
    }
    let offset = bin.len();
    bin.extend(bytes);
    json!({"buffer": 0, "byteOffset": offset, "byteLength": bin.len() - offset})
}

pub fn png(pixels: [u8; 8]) -> Vec<u8> {
    let mut bytes = Vec::new();
    PngEncoder::new(&mut bytes)
        .write_image(&pixels, 2, 1, ExtendedColorType::Rgba8)
        .unwrap();
    bytes
}

pub fn textured_quad() -> (Value, Vec<u8>) {
    let mut bin = Vec::new();
    let vertices = [
        [-1.0_f32, -1.0, 0.0],
        [1.0, -1.0, 0.0],
        [-1.0, 1.0, 0.0],
        [1.0, 1.0, 0.0],
    ];
    let views = [
        view(
            &mut bin,
            vertices.into_iter().flatten().flat_map(f32::to_le_bytes),
        ),
        view(
            &mut bin,
            [0.0_f32, 0.0, 1.0]
                .repeat(4)
                .into_iter()
                .flat_map(f32::to_le_bytes),
        ),
        view(
            &mut bin,
            [0.0_f32, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0]
                .into_iter()
                .flat_map(f32::to_le_bytes),
        ),
        view(
            &mut bin,
            [0_u16, 1, 2, 2, 1, 3]
                .into_iter()
                .flat_map(u16::to_le_bytes),
        ),
        view(&mut bin, png([255, 0, 0, 255, 0, 255, 0, 255])),
        view(&mut bin, png([0, 0, 255, 255, 255, 255, 0, 255])),
    ];
    let root = json!({
        "asset": {"version":"2.0"},
        "scene": 0,
        "scenes": [{"nodes":[0]}],
        "nodes": [{"name":"Quad","mesh":0}],
        "meshes": [{"primitives":[{
            "attributes":{"POSITION":0,"NORMAL":1,"TEXCOORD_0":2},
            "indices":3,"material":0
        }]}],
        "materials": [{
            "pbrMetallicRoughness": {
                "baseColorFactor":[0.5,0.5,0.5,1.0],
                "baseColorTexture":{"index":0},
                "metallicFactor":0.0,"roughnessFactor":1.0
            },
            "emissiveFactor":[0.5,0.5,0.5],
            "emissiveTexture":{"index":1}
        }],
        "images":[{"bufferView":4,"mimeType":"image/png"},{"bufferView":5,"mimeType":"image/png"}],
        "samplers":[{"wrapS":33071,"wrapT":33071,"magFilter":9728,"minFilter":9728}],
        "textures":[{"source":0,"sampler":0},{"source":1,"sampler":0}],
        "buffers":[{"byteLength":bin.len()}],
        "bufferViews":views,
        "accessors":[
            {"bufferView":0,"componentType":5126,"count":4,"type":"VEC3","min":[-1,-1,0],"max":[1,1,0]},
            {"bufferView":1,"componentType":5126,"count":4,"type":"VEC3"},
            {"bufferView":2,"componentType":5126,"count":4,"type":"VEC2"},
            {"bufferView":3,"componentType":5123,"count":6,"type":"SCALAR"}
        ]
    });
    (root, bin)
}
