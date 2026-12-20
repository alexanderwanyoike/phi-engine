use std::f32::consts::TAU;

use image::{codecs::jpeg::JpegEncoder, RgbImage};
use serde_json::{json, Value};

#[path = "../gltf_fixture/glb.rs"]
mod glb;

const TEXTURE_SIZE: u32 = 256;

/// The cells of the torus around the ring and around the tube.
#[derive(Clone, Copy)]
pub struct Cells {
    pub ring: u32,
    pub tube: u32,
}

impl Default for Cells {
    /// The density of a Meshy export.
    fn default() -> Self {
        Self {
            ring: 150,
            tube: 100,
        }
    }
}

struct Vertex {
    position: [f32; 3],
    normal: [f32; 3],
    uv: [f32; 2],
}

fn vertex(cells: Cells, ring: u32, tube: u32) -> Vertex {
    let u = ring as f32 / cells.ring as f32;
    let v = tube as f32 / cells.tube as f32;
    let (sin_ring, cos_ring) = (u * TAU).sin_cos();
    let (sin_tube, cos_tube) = (v * TAU).sin_cos();
    let radius = 0.75 + 0.28 * cos_tube;
    Vertex {
        position: [radius * cos_ring, radius * sin_ring, 0.28 * sin_tube],
        normal: [cos_tube * cos_ring, cos_tube * sin_ring, sin_tube],
        uv: [u, v],
    }
}

fn geometry(cells: Cells) -> Vec<Vertex> {
    let mut vertices = Vec::with_capacity((cells.ring * cells.tube * 6) as usize);
    for r in 0..cells.ring {
        for t in 0..cells.tube {
            vertices.extend([
                vertex(cells, r, t),
                vertex(cells, r + 1, t),
                vertex(cells, r + 1, t + 1),
                vertex(cells, r, t),
                vertex(cells, r + 1, t + 1),
                vertex(cells, r, t + 1),
            ]);
        }
    }
    vertices
}

fn jpeg(pixel: impl Fn(u32, u32) -> image::Rgb<u8>) -> Vec<u8> {
    let image = RgbImage::from_fn(TEXTURE_SIZE, TEXTURE_SIZE, pixel);
    let mut bytes = Vec::new();
    JpegEncoder::new_with_quality(&mut bytes, 90)
        .encode_image(&image)
        .unwrap();
    bytes
}

fn view(binary: &mut Vec<u8>, bytes: impl IntoIterator<Item = u8>) -> Value {
    while !binary.len().is_multiple_of(4) {
        binary.push(0);
    }
    let offset = binary.len();
    binary.extend(bytes);
    json!({"buffer": 0, "byteOffset": offset, "byteLength": binary.len() - offset})
}

pub fn glb(cells: Cells) -> Vec<u8> {
    let vertices = geometry(cells);
    let count = vertices.len() as u32;
    let mut binary = Vec::new();
    let views = vec![
        view(
            &mut binary,
            vertices
                .iter()
                .flat_map(|v| v.position)
                .flat_map(f32::to_le_bytes),
        ),
        view(
            &mut binary,
            vertices
                .iter()
                .flat_map(|v| v.normal)
                .flat_map(f32::to_le_bytes),
        ),
        view(
            &mut binary,
            vertices
                .iter()
                .flat_map(|v| v.uv)
                .flat_map(f32::to_le_bytes),
        ),
        view(&mut binary, (0..count).flat_map(u32::to_le_bytes)),
        view(
            &mut binary,
            jpeg(|x, y| {
                let shade = if (x / 32 + y / 32).is_multiple_of(2) {
                    35
                } else {
                    0
                };
                image::Rgb([210 + shade, 100 + shade, 45])
            }),
        ),
        view(
            &mut binary,
            jpeg(|x, _| image::Rgb([0, 120 + (x / 4) as u8, 64])),
        ),
        // Grooves around the tube, as a sculpted Meshy normal map has. Each texel holds the
        // tangent space normal (x, 0, z) as (n + 1) / 2.
        view(
            &mut binary,
            jpeg(|x, _| {
                let lean = 0.6 * (x as f32 * TAU / 32.0).sin();
                let z = (1.0 - lean * lean).sqrt();
                let encode = |value: f32| ((value + 1.0) * 127.5).round() as u8;
                image::Rgb([encode(lean), 128, encode(z)])
            }),
        ),
        view(
            &mut binary,
            jpeg(|x, y| {
                if x / 16 % 2 == 0 && (70..186).contains(&y) {
                    image::Rgb([20, 220, 255])
                } else {
                    image::Rgb([0, 0, 0])
                }
            }),
        ),
    ];
    glb::glb(
        json!({
            "asset": {"version": "2.0"},
            "scene": 0,
            "scenes": [{"nodes": [0]}],
            "nodes": [{"name": "Ring", "mesh": 0}],
            "meshes": [{"primitives": [{
                "attributes": {"POSITION": 0, "NORMAL": 1, "TEXCOORD_0": 2},
                "indices": 3, "material": 0
            }]}],
            "buffers": [{"byteLength": binary.len()}],
            "bufferViews": views,
            "accessors": [
                {"bufferView": 0, "componentType": 5126, "count": count, "type": "VEC3", "min": [-1.03,-1.03,-0.28], "max": [1.03,1.03,0.28]},
                {"bufferView": 1, "componentType": 5126, "count": count, "type": "VEC3"},
                {"bufferView": 2, "componentType": 5126, "count": count, "type": "VEC2"},
                {"bufferView": 3, "componentType": 5125, "count": count, "type": "SCALAR"}
            ],
            "images": [
                {"bufferView": 4, "mimeType": "image/jpeg"},
                {"bufferView": 5, "mimeType": "image/jpeg"},
                {"bufferView": 6, "mimeType": "image/jpeg"},
                {"bufferView": 7, "mimeType": "image/jpeg"}
            ],
            "samplers": [{"magFilter": 9729, "minFilter": 9987}],
            "textures": [
                {"source": 0, "sampler": 0},
                {"source": 1, "sampler": 0},
                {"source": 2, "sampler": 0},
                {"source": 3, "sampler": 0}
            ],
            "materials": [{
                "pbrMetallicRoughness": {
                    "baseColorFactor": [0.85, 0.35, 0.12, 1.0],
                    "baseColorTexture": {"index": 0},
                    "metallicFactor": 0.15,
                    "roughnessFactor": 0.7,
                    "metallicRoughnessTexture": {"index": 1}
                },
                "normalTexture": {"index": 2},
                "emissiveFactor": [0.2, 0.8, 0.9],
                "emissiveTexture": {"index": 3}
            }]
        }),
        binary,
    )
}
