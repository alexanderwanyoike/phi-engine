//! A character for cloth, made in code: `Root`, `Torso` and `Neck`, and two tails of a given
//! number of rows, normally `TAIL_ROWS`, and `TAIL_COLUMNS` columns. Each tail bone is a child of `Neck`, and the bone
//! of tail `A`, row `r` and column `c` has the name `TailA_r_c`. Row 0 is at the neck, and each row
//! is 0.025 below the row above it. The columns are 0.04 apart, and the two tails are 0.04
//! apart, behind the torso.
//!
//! The mesh `Tails` has one vertex at each tail bone, skinned to that bone only, and two triangles
//! for each cell of the grid, with a double-sided material.
//!
//! `Torso` also has the arms `LeftArm` and `RightArm` and a cape of `CAPE_ROWS` rows of 3 bones in
//! front of it. The bone of row `r` and column `c` has the name `Cape_r_c`. In row 0 the left bone
//! is a child of `LeftArm`, the middle bone of `Torso` and the right bone of `RightArm`, and each
//! other cape bone is a child of `Torso`. The cape has no mesh.
//!
//! The clips move only `Neck`: `idle` holds it still, `walk` sways it in one second,
//! `turn` turns it 160 degrees around Y in 0.5 seconds, and `jump` lifts it 0.4 and puts it back
//! in 0.8 seconds.

use glam::{Mat4, Quat, Vec3};
use serde_json::{json, Value};

#[path = "animation.rs"]
pub mod animation;
#[path = "glb.rs"]
pub mod glb;

pub const TAIL_ROWS: usize = 31;
pub const TAIL_COLUMNS: usize = 3;
pub const CAPE_ROWS: usize = 5;
pub const CAPE_COLUMNS: usize = 3;

const TORSO: usize = 1;
const SHOULDER: f32 = 0.4;
const ARM_X: f32 = 0.25;
const CAPE_FRONT: f32 = 0.15;
const CAPE_ROW_STEP: f32 = 0.1;

const NECK: usize = 2;
const NECK_REST: [f32; 3] = [0.0, 0.5, 0.0];
const ROW_STEP: f32 = 0.025;
const COLUMN_STEP: f32 = 0.04;
const TAIL_BACK: f32 = -0.15;
const TAIL_X: [(char, f32); 2] = [('A', -0.1), ('B', 0.02)];

/// The bone names of tail `A` or `B` with `rows` rows, in row order, as the `bones` of a cloth
/// piece.
pub fn tail_bones(tail: char, rows: usize) -> Vec<String> {
    (0..rows)
        .flat_map(|row| (0..TAIL_COLUMNS).map(move |column| format!("Tail{tail}_{row}_{column}")))
        .collect()
}

/// The bone names of the cape, in row order, as the `bones` of a cloth piece.
pub fn cape_bones() -> Vec<String> {
    (0..CAPE_ROWS)
        .flat_map(|row| (0..CAPE_COLUMNS).map(move |column| format!("Cape_{row}_{column}")))
        .collect()
}

/// The arms, and the cape below the arms and the torso.
fn add_arms_and_cape(nodes: &mut Vec<Value>) {
    let child = |nodes: &mut Vec<Value>, parent: usize, node: Value| {
        let index = nodes.len();
        nodes[parent]["children"]
            .as_array_mut()
            .unwrap()
            .push(json!(index));
        nodes.push(node);
        index
    };
    let arms = [("LeftArm", -ARM_X), ("RightArm", ARM_X)].map(|(name, x)| {
        let arm = json!({ "name": name, "translation": [x, SHOULDER, 0.0], "children": [] });
        child(nodes, TORSO, arm)
    });
    for (index, name) in cape_bones().into_iter().enumerate() {
        let (row, column) = (index / CAPE_COLUMNS, index % CAPE_COLUMNS);
        let x = ARM_X * (column as f32 - 1.0);
        let (parent, translation) = match (row, column) {
            (0, 0) => (arms[0], [0.0, 0.0, CAPE_FRONT]),
            (0, 2) => (arms[1], [0.0, 0.0, CAPE_FRONT]),
            _ => (
                TORSO,
                [x, SHOULDER - CAPE_ROW_STEP * row as f32, CAPE_FRONT],
            ),
        };
        child(
            nodes,
            parent,
            json!({ "name": name, "translation": translation }),
        );
    }
}

/// The model with `rows` rows in each tail.
pub fn cloth_character(rows: usize) -> Vec<u8> {
    let mut nodes = vec![
        json!({ "name": "Root", "children": [1, 3] }),
        json!({ "name": "Torso", "translation": [0.0, 1.0, 0.0], "children": [NECK] }),
        json!({ "name": "Neck", "translation": NECK_REST, "children": [] }),
        json!({ "name": "Tails", "mesh": 0, "skin": 0 }),
    ];
    for (tail, first_x) in TAIL_X {
        for (index, name) in tail_bones(tail, rows).into_iter().enumerate() {
            let (row, column) = (index / TAIL_COLUMNS, index % TAIL_COLUMNS);
            let translation = [
                first_x + COLUMN_STEP * column as f32,
                -ROW_STEP * row as f32,
                TAIL_BACK,
            ];
            let index = nodes.len();
            nodes[NECK]["children"]
                .as_array_mut()
                .unwrap()
                .push(json!(index));
            nodes.push(json!({ "name": name, "translation": translation }));
        }
    }
    add_arms_and_cape(&mut nodes);
    let mut root = json!({
        "asset": { "version": "2.0" },
        "scene": 0,
        "scenes": [{ "nodes": [0] }],
        "nodes": nodes,
        "buffers": [{ "byteLength": 0 }],
        "bufferViews": [],
        "accessors": []
    });
    let mut bin = Vec::new();
    add_tails_mesh(&mut root, &mut bin, rows);
    let still = [NECK_REST, NECK_REST];
    neck_clip(
        &mut root,
        &mut bin,
        "idle",
        "translation",
        &[0.0, 1.0],
        &still,
    );
    let walk = [sway(0.0), sway(5.0), sway(0.0), sway(-5.0), sway(0.0)];
    let times = [0.0, 0.25, 0.5, 0.75, 1.0];
    neck_clip(&mut root, &mut bin, "walk", "rotation", &times, &walk);
    let turning = [turn(0.0), turn(80.0), turn(160.0)];
    neck_clip(
        &mut root,
        &mut bin,
        "turn",
        "rotation",
        &[0.0, 0.25, 0.5],
        &turning,
    );
    let jump = [NECK_REST, [0.0, 0.9, 0.0], NECK_REST];
    neck_clip(
        &mut root,
        &mut bin,
        "jump",
        "translation",
        &[0.0, 0.4, 0.8],
        &jump,
    );
    glb::glb(root, bin)
}

fn neck_clip<const N: usize>(
    root: &mut Value,
    bin: &mut Vec<u8>,
    name: &str,
    property: &str,
    times: &[f32],
    values: &[[f32; N]],
) {
    let clip = animation::add_animation(root, Some(name));
    animation::add_track(
        root,
        bin,
        clip,
        animation::Track {
            node: NECK,
            property,
            interpolation: "LINEAR",
            times,
            values,
        },
    );
}

fn sway(degrees: f32) -> [f32; 4] {
    Quat::from_rotation_z(degrees.to_radians()).to_array()
}

fn turn(degrees: f32) -> [f32; 4] {
    Quat::from_rotation_y(degrees.to_radians()).to_array()
}

/// The place of each tail bone in the model, in the order of the joints of the skin.
fn tail_places(rows: usize) -> Vec<Vec3> {
    let neck = Vec3::new(0.0, 1.0, 0.0) + Vec3::from(NECK_REST);
    TAIL_X
        .iter()
        .flat_map(|&(_, first_x)| {
            (0..rows * TAIL_COLUMNS).map(move |index| {
                let (row, column) = (index / TAIL_COLUMNS, index % TAIL_COLUMNS);
                neck + Vec3::new(
                    first_x + COLUMN_STEP * column as f32,
                    -ROW_STEP * row as f32,
                    TAIL_BACK,
                )
            })
        })
        .collect()
}

fn add_tails_mesh(root: &mut Value, bin: &mut Vec<u8>, rows: usize) {
    let places = tail_places(rows);
    let count = places.len();
    let floats = |values: Vec<f32>| values.into_iter().flat_map(f32::to_le_bytes).collect();
    let positions = add_accessor(
        root,
        bin,
        floats(places.iter().flat_map(|place| place.to_array()).collect()),
        (5126, "VEC3", count),
    );
    let (min, max) = places
        .iter()
        .fold((places[0], places[0]), |(min, max), &place| {
            (min.min(place), max.max(place))
        });
    root["accessors"][positions]["min"] = json!(min.to_array());
    root["accessors"][positions]["max"] = json!(max.to_array());
    let normals = add_accessor(
        root,
        bin,
        floats([0.0, 0.0, -1.0].repeat(count)),
        (5126, "VEC3", count),
    );
    let joints = add_accessor(
        root,
        bin,
        (0..count as u16)
            .flat_map(|joint| [joint, 0, 0, 0])
            .flat_map(u16::to_le_bytes)
            .collect(),
        (5123, "VEC4", count),
    );
    let weights = add_accessor(
        root,
        bin,
        floats([1.0, 0.0, 0.0, 0.0].repeat(count)),
        (5126, "VEC4", count),
    );
    let tail = (rows * TAIL_COLUMNS) as u16;
    let columns = TAIL_COLUMNS as u16;
    let indices: Vec<u16> = (0..TAIL_X.len() as u16)
        .flat_map(|tail_index| {
            (0..rows as u16 - 1).flat_map(move |row| {
                (0..columns - 1).flat_map(move |column| {
                    let a = tail_index * tail + row * columns + column;
                    let (b, c, d) = (a + 1, a + columns, a + columns + 1);
                    [a, b, c, b, d, c]
                })
            })
        })
        .collect();
    let index_count = indices.len();
    let indices = add_accessor(
        root,
        bin,
        indices.into_iter().flat_map(u16::to_le_bytes).collect(),
        (5123, "SCALAR", index_count),
    );
    let binds = add_accessor(
        root,
        bin,
        floats(
            places
                .iter()
                .flat_map(|&place| Mat4::from_translation(-place).to_cols_array())
                .collect(),
        ),
        (5126, "MAT4", count),
    );
    let first_bone = 4;
    root["skins"] = json!([{
        "joints": (first_bone..first_bone + count).collect::<Vec<_>>(),
        "inverseBindMatrices": binds,
        "skeleton": 0
    }]);
    root["materials"] = json!([{
        "name": "Cloth",
        "doubleSided": true,
        "pbrMetallicRoughness": { "baseColorFactor": [0.85, 0.2, 0.25, 1.0], "metallicFactor": 0.0 }
    }]);
    root["meshes"] = json!([{ "primitives": [{
        "attributes": { "POSITION": positions, "NORMAL": normals, "JOINTS_0": joints, "WEIGHTS_0": weights },
        "indices": indices,
        "material": 0
    }] }]);
}

/// Appends `bytes` to the buffer as a new view and accessor, and gives the index of the accessor.
fn add_accessor(
    root: &mut Value,
    bin: &mut Vec<u8>,
    bytes: Vec<u8>,
    (component_type, kind, count): (u32, &str, usize),
) -> usize {
    while !bin.len().is_multiple_of(4) {
        bin.push(0);
    }
    let views = root["bufferViews"].as_array_mut().unwrap();
    views.push(json!({ "buffer": 0, "byteOffset": bin.len(), "byteLength": bytes.len() }));
    let view = views.len() - 1;
    bin.extend(bytes);
    let accessors = root["accessors"].as_array_mut().unwrap();
    accessors.push(json!({ "bufferView": view, "componentType": component_type, "count": count, "type": kind }));
    let accessor = accessors.len() - 1;
    root["buffers"][0]["byteLength"] = json!(bin.len());
    accessor
}
