//! A skinned human of 1.8 m made of one tube around each bone. The mesh is in metres and the bones
//! are in centimetres, below an armature with the scale 0.01.

use glam::{Mat4, Quat, Vec3};
use serde_json::{json, Value};

const CENTIMETRES: f32 = 100.0;
/// The nodes of the model before the first bone.
const FIRST_BONE: usize = 2;

/// A bone from `head` to `tail` in metres, with a tube of `rings` rings around it.
pub struct Limb {
    pub name: &'static str,
    pub parent: Option<&'static str>,
    pub head: Vec3,
    pub tail: Vec3,
    pub radius: f32,
    pub rings: usize,
    /// The vertices of one ring.
    pub corners: usize,
    /// The units of the space of the bone in one metre.
    pub units: f32,
}

fn limb(
    name: &'static str,
    parent: Option<&'static str>,
    [head, tail]: [[f32; 3]; 2],
    radius: f32,
) -> Limb {
    Limb {
        name,
        parent,
        head: Vec3::from(head),
        tail: Vec3::from(tail),
        radius,
        rings: 4,
        corners: 8,
        units: CENTIMETRES,
    }
}

/// The hips and the spine bones are short, as in many game characters.
#[rustfmt::skip]
pub fn human() -> Vec<Limb> {
    let mut limbs = vec![
        limb("Hips", None, [[0.0, 1.0, 0.0], [0.0, 1.1, 0.0]], 0.14),
        limb("Spine", Some("Hips"), [[0.0, 1.1, 0.0], [0.0, 1.2, 0.0]], 0.13),
        limb("Chest", Some("Spine"), [[0.0, 1.2, 0.0], [0.0, 1.45, 0.0]], 0.14),
        limb("Neck", Some("Chest"), [[0.0, 1.45, 0.0], [0.0, 1.55, 0.0]], 0.05),
        limb("Head", Some("Neck"), [[0.0, 1.55, 0.0], [0.0, 1.8, 0.0]], 0.09),
    ];
    for (x, [arm, fore_arm, hand, thigh, shin, foot]) in [
        (1.0, ["LeftArm", "LeftForeArm", "LeftHand", "LeftThigh", "LeftShin", "LeftFoot"]),
        (-1.0, ["RightArm", "RightForeArm", "RightHand", "RightThigh", "RightShin", "RightFoot"]),
    ] {
        limbs.extend([
            limb(arm, Some("Chest"), [[0.2 * x, 1.4, 0.0], [0.32 * x, 1.15, 0.0]], 0.05),
            limb(fore_arm, Some(arm), [[0.32 * x, 1.15, 0.0], [0.42 * x, 0.92, 0.0]], 0.045),
            limb(hand, Some(fore_arm), [[0.42 * x, 0.92, 0.0], [0.48 * x, 0.76, 0.0]], 0.04),
            limb(thigh, Some("Hips"), [[0.1 * x, 0.95, 0.0], [0.1 * x, 0.5, 0.0]], 0.085),
            limb(shin, Some(thigh), [[0.1 * x, 0.5, 0.0], [0.1 * x, 0.08, 0.0]], 0.06),
            limb(foot, Some(shin), [[0.1 * x, 0.08, 0.0], [0.1 * x, 0.04, 0.2]], 0.045),
        ]);
    }
    limbs
}

/// The bone from the space of the bone to the model, in metres. +Y goes to the tail.
fn bind(limb: &Limb) -> Mat4 {
    let turn = Quat::from_rotation_arc(Vec3::Y, (limb.tail - limb.head).normalize());
    let scale = Vec3::splat(1.0 / limb.units);
    Mat4::from_scale_rotation_translation(scale, turn, limb.head)
}

/// The skinned model of the limbs. A limb comes after its parent.
pub fn skinned_model(limbs: &[Limb]) -> (Value, Vec<u8>) {
    let armature = Mat4::from_scale(Vec3::splat(1.0 / CENTIMETRES));
    let at = |name: &str| limbs.iter().position(|limb| limb.name == name).unwrap();
    let mut nodes = vec![
        json!({ "name": "Armature", "scale": [0.01, 0.01, 0.01], "children": [] }),
        json!({ "name": "Skin", "mesh": 0, "skin": 0 }),
    ];
    for limb in limbs {
        let above = limb
            .parent
            .map_or(armature, |parent| bind(&limbs[at(parent)]));
        let (scale, turn, place) = (above.inverse() * bind(limb)).to_scale_rotation_translation();
        nodes.push(json!({
            "name": limb.name, "translation": place.to_array(), "rotation": turn.to_array(),
            "scale": scale.to_array(),
            "children": []
        }));
    }
    for (index, limb) in limbs.iter().enumerate() {
        let above = limb.parent.map_or(0, |parent| FIRST_BONE + at(parent));
        add_child(&mut nodes, above, FIRST_BONE + index);
        let length = limb.head.distance(limb.tail) * limb.units;
        let end = nodes.len();
        nodes.push(
            json!({ "name": format!("{}End", limb.name), "translation": [0.0, length, 0.0] }),
        );
        add_child(&mut nodes, FIRST_BONE + index, end);
    }

    let mut buffers = Buffers::default();
    let (mut positions, mut joints, mut weights, mut indices) = (vec![], vec![], vec![], vec![]);
    for (index, limb) in limbs.iter().enumerate() {
        let above = limb.parent.map_or(index, at);
        let length = limb.head.distance(limb.tail);
        for ring in 0..limb.rings {
            let first = positions.len() / 3;
            for corner in 0..limb.corners {
                let angle = std::f32::consts::TAU * corner as f32 / limb.corners as f32;
                let up = length * (ring as f32 + 0.5) / limb.rings as f32;
                let point = Vec3::new(limb.radius * angle.cos(), up, limb.radius * angle.sin());
                let point = bind(limb).transform_point3(point * limb.units);
                positions.extend(point.to_array());
                joints.extend([above as u16, index as u16, 0, 0]);
                weights.extend([0.25_f32, 0.75, 0.0, 0.0]);
                let next = first + (corner + 1) % limb.corners;
                indices.extend([first as u16, (first + corner) as u16, next as u16]);
            }
        }
    }
    let count = positions.len() / 3;
    let normals = [0.0_f32, 1.0, 0.0].repeat(count);
    let binds = limbs
        .iter()
        .flat_map(|limb| bind(limb).inverse().to_cols_array());
    let floats = |values: Vec<f32>| values.into_iter().flat_map(f32::to_le_bytes).collect();
    let shorts = |values: Vec<u16>| values.into_iter().flat_map(u16::to_le_bytes).collect();
    let index_count = indices.len();
    buffers.push(floats(positions), 5126, "VEC3", count);
    buffers.accessors[0]["min"] = json!([-1.0, 0.0, -1.0]);
    buffers.accessors[0]["max"] = json!([1.0, 2.0, 1.0]);
    buffers.push(floats(normals), 5126, "VEC3", count);
    buffers.push(shorts(joints), 5123, "VEC4", count);
    buffers.push(floats(weights), 5126, "VEC4", count);
    buffers.push(shorts(indices), 5123, "SCALAR", index_count);
    buffers.push(floats(binds.collect()), 5126, "MAT4", limbs.len());
    let bones: Vec<usize> = (0..limbs.len()).map(|index| FIRST_BONE + index).collect();
    let root = json!({
        "asset": { "version": "2.0" },
        "scene": 0,
        "scenes": [{ "nodes": [0, 1] }],
        "nodes": nodes,
        "skins": [{ "joints": bones, "inverseBindMatrices": 5 }],
        "meshes": [{ "primitives": [{
            "attributes": { "POSITION": 0, "NORMAL": 1, "JOINTS_0": 2, "WEIGHTS_0": 3 },
            "indices": 4
        }] }],
        "buffers": [{ "byteLength": buffers.bytes.len() }],
        "bufferViews": buffers.views,
        "accessors": buffers.accessors
    });
    (root, buffers.bytes)
}

fn add_child(nodes: &mut [Value], above: usize, child: usize) {
    nodes[above]["children"]
        .as_array_mut()
        .unwrap()
        .push(json!(child));
}

#[derive(Default)]
struct Buffers {
    bytes: Vec<u8>,
    views: Vec<Value>,
    accessors: Vec<Value>,
}

impl Buffers {
    fn push(&mut self, bytes: Vec<u8>, component: u32, kind: &str, count: usize) {
        self.bytes.resize(self.bytes.len().next_multiple_of(4), 0);
        self.views.push(json!({
            "buffer": 0, "byteOffset": self.bytes.len(), "byteLength": bytes.len()
        }));
        self.bytes.extend(bytes);
        self.accessors.push(json!({
            "bufferView": self.views.len() - 1, "componentType": component, "count": count,
            "type": kind
        }));
    }
}
