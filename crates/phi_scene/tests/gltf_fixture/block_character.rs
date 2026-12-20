//! A character of boxes made in code: hips, two legs, a spine with a torso, a head and two arms.
//! `Walk` swings the legs and the arms, `Aim` stands with the arms raised to the front, and
//! `AimWalk` is one pose with the legs of `Walk` at 0.25 seconds and the arms of `Aim`. `Punch`
//! throws the right arm to the front in 0.15 seconds and brings it back by 0.5 seconds.

use glam::Quat;
use serde_json::{json, Value};

#[path = "animation.rs"]
mod animation;
#[path = "glb.rs"]
mod glb;

const BODY: usize = 0;
const LEGS: usize = 1;
const ARMS: usize = 2;
const HEAD: usize = 3;

struct Nodes(Vec<Value>);

impl Nodes {
    fn add(&mut self, name: &str, translation: [f32; 3]) -> usize {
        self.0
            .push(json!({"name": name, "translation": translation}));
        self.0.len() - 1
    }

    fn block(
        &mut self,
        parent: usize,
        name: &str,
        offset: [f32; 3],
        size: [f32; 3],
        material: usize,
    ) {
        let block = self.0.len();
        self.0
            .push(json!({"name": name, "translation": offset, "scale": size, "mesh": material}));
        self.child(parent, block);
    }

    fn child(&mut self, parent: usize, child: usize) {
        let node = self.0[parent].as_object_mut().unwrap();
        node.entry("children")
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .unwrap()
            .push(json!(child));
    }
}

fn swing(degrees: f32) -> [f32; 4] {
    Quat::from_rotation_x(degrees.to_radians()).to_array()
}

pub fn block_character() -> Vec<u8> {
    let mut nodes = Nodes(Vec::new());
    let block = nodes.add("Block", [0.0, 0.0, 0.0]);
    let hips = nodes.add("Hips", [0.0, 0.9, 0.0]);
    nodes.child(block, hips);
    nodes.block(hips, "HipsBlock", [0.0, 0.0, 0.0], [0.5, 0.2, 0.3], BODY);
    let leg_left = nodes.add("LegLeft", [-0.14, 0.0, 0.0]);
    let leg_right = nodes.add("LegRight", [0.14, 0.0, 0.0]);
    for leg in [leg_left, leg_right] {
        nodes.child(hips, leg);
    }
    nodes.block(
        leg_left,
        "LegLeftBlock",
        [0.0, -0.45, 0.0],
        [0.18, 0.9, 0.2],
        LEGS,
    );
    nodes.block(
        leg_right,
        "LegRightBlock",
        [0.0, -0.45, 0.0],
        [0.18, 0.9, 0.2],
        LEGS,
    );
    let spine = nodes.add("Spine", [0.0, 0.1, 0.0]);
    nodes.child(hips, spine);
    nodes.block(spine, "Torso", [0.0, 0.3, 0.0], [0.5, 0.6, 0.3], BODY);
    let head = nodes.add("Head", [0.0, 0.62, 0.0]);
    nodes.child(spine, head);
    nodes.block(head, "HeadBlock", [0.0, 0.16, 0.0], [0.3, 0.3, 0.3], HEAD);
    let arm_left = nodes.add("ArmLeft", [-0.34, 0.55, 0.0]);
    let arm_right = nodes.add("ArmRight", [0.34, 0.55, 0.0]);
    for arm in [arm_left, arm_right] {
        nodes.child(spine, arm);
    }
    nodes.block(
        arm_left,
        "ArmLeftBlock",
        [0.0, -0.33, 0.0],
        [0.14, 0.7, 0.14],
        ARMS,
    );
    nodes.block(
        arm_right,
        "ArmRightBlock",
        [0.0, -0.33, 0.0],
        [0.14, 0.7, 0.14],
        ARMS,
    );

    let mut bin = Vec::new();
    let positions = append(&mut bin, cube_positions().into_iter().flatten());
    let normals = append(&mut bin, cube_normals().into_iter().flatten());
    let indices_offset = bin.len();
    let indices: Vec<u16> = (0..6_u16)
        .flat_map(|face| {
            let a = face * 4;
            [a, a + 1, a + 2, a, a + 2, a + 3]
        })
        .collect();
    bin.extend(indices.iter().flat_map(|index| index.to_le_bytes()));
    let colors = [
        [0.20, 0.45, 0.95],
        [0.15, 0.18, 0.30],
        [0.98, 0.55, 0.10],
        [0.95, 0.85, 0.70],
    ];
    let mut root = json!({
        "asset": {"version": "2.0"},
        "scene": 0,
        "scenes": [{"nodes": [block]}],
        "nodes": nodes.0,
        "buffers": [{"byteLength": bin.len()}],
        "bufferViews": [
            {"buffer": 0, "byteOffset": positions, "byteLength": 24 * 12},
            {"buffer": 0, "byteOffset": normals, "byteLength": 24 * 12},
            {"buffer": 0, "byteOffset": indices_offset, "byteLength": 36 * 2}
        ],
        "accessors": [
            {"bufferView": 0, "componentType": 5126, "count": 24, "type": "VEC3",
             "min": [-0.5, -0.5, -0.5], "max": [0.5, 0.5, 0.5]},
            {"bufferView": 1, "componentType": 5126, "count": 24, "type": "VEC3"},
            {"bufferView": 2, "componentType": 5123, "count": 36, "type": "SCALAR"}
        ],
        "materials": colors.iter().map(|color| json!({
            "pbrMetallicRoughness": {
                "baseColorFactor": [color[0], color[1], color[2], 1.0],
                "metallicFactor": 0.0,
                "roughnessFactor": 0.8
            },
            "emissiveFactor": [color[0] * 0.25, color[1] * 0.25, color[2] * 0.25]
        })).collect::<Vec<_>>(),
        "meshes": (0..colors.len()).map(|material| json!({
            "primitives": [{"attributes": {"POSITION": 0, "NORMAL": 1}, "indices": 2, "material": material}]
        })).collect::<Vec<_>>()
    });

    let walk = animation::add_animation(&mut root, Some("Walk"));
    let times = [0.0, 0.25, 0.5, 0.75, 1.0];
    for (node, sign) in [
        (leg_left, 1.0),
        (leg_right, -1.0),
        (arm_left, -0.8),
        (arm_right, 0.8),
    ] {
        let values = [0.0, 30.0, 0.0, -30.0, 0.0].map(|degrees| swing(sign * degrees));
        add_rotation(&mut root, &mut bin, walk, node, &times, &values);
    }
    let aim = animation::add_animation(&mut root, Some("Aim"));
    let arms = [(arm_left, -90.0), (arm_right, -90.0)];
    let standing = [(leg_left, 0.0), (leg_right, 0.0)];
    add_pose(&mut root, &mut bin, aim, &[standing, arms].concat());
    let aim_walk = animation::add_animation(&mut root, Some("AimWalk"));
    let stride = [(leg_left, 30.0), (leg_right, -30.0)];
    add_pose(&mut root, &mut bin, aim_walk, &[stride, arms].concat());
    let punch = animation::add_animation(&mut root, Some("Punch"));
    let times = [0.0, 0.15, 0.25, 0.5];
    let throw = [0.0, -95.0, -95.0, 0.0].map(swing);
    add_rotation(&mut root, &mut bin, punch, arm_right, &times, &throw);
    let guard = [0.0, 20.0, 20.0, 0.0].map(swing);
    add_rotation(&mut root, &mut bin, punch, arm_left, &times, &guard);
    glb::glb(root, bin)
}

/// Holds each node at its angle for the whole clip.
fn add_pose(root: &mut Value, bin: &mut Vec<u8>, clip: usize, pose: &[(usize, f32)]) {
    for &(node, degrees) in pose {
        add_rotation(root, bin, clip, node, &[0.0, 1.0], &[swing(degrees); 2]);
    }
}

fn add_rotation(
    root: &mut Value,
    bin: &mut Vec<u8>,
    clip: usize,
    node: usize,
    times: &[f32],
    values: &[[f32; 4]],
) {
    animation::add_track(
        root,
        bin,
        clip,
        animation::Track {
            node,
            property: "rotation",
            interpolation: "LINEAR",
            times,
            values,
        },
    );
}

fn append(bin: &mut Vec<u8>, values: impl Iterator<Item = f32>) -> usize {
    let offset = bin.len();
    bin.extend(values.flat_map(f32::to_le_bytes));
    offset
}

/// Four corners for each face, counter-clockwise when seen from outside.
fn cube_positions() -> Vec<[f32; 3]> {
    let mut positions = Vec::with_capacity(24);
    for normal in cube_face_normals() {
        let (u, v) = face_axes(normal);
        for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            positions.push(std::array::from_fn(|axis| {
                0.5 * (normal[axis] + a * u[axis] + b * v[axis])
            }));
        }
    }
    positions
}

fn cube_normals() -> Vec<[f32; 3]> {
    cube_face_normals()
        .into_iter()
        .flat_map(|normal| [normal; 4])
        .collect()
}

fn cube_face_normals() -> [[f32; 3]; 6] {
    [
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0],
    ]
}

/// Two axes of the face plane with `u` x `v` equal to the normal, so the winding faces out.
fn face_axes(normal: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    let n = glam::Vec3::from(normal);
    let u = if n.y.abs() > 0.5 {
        glam::Vec3::X
    } else {
        glam::Vec3::Y.cross(n)
    };
    let v = n.cross(u);
    (u.to_array(), v.to_array())
}
