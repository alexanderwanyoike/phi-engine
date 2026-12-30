//! A character for cloth, made in code: `Root`, `Torso` and `Neck`, and two tails of
//! `TAIL_ROWS` rows and `TAIL_COLUMNS` columns. Each tail bone is a child of `Neck`, and the bone
//! of tail `A`, row `r` and column `c` has the name `TailA_r_c`. Row 0 is at the neck, and each row
//! is 0.025 below the row above it. The columns are 0.04 apart, and the two tails are 0.04
//! apart, behind the torso.
//!
//! The clips move only `Neck`: `idle` holds it still, `walk` bobs and sways it in one second,
//! `turn` turns it 160 degrees around Y in 0.5 seconds, and `jump` lifts it 0.4 and puts it back
//! in 0.8 seconds.

use glam::Quat;
use serde_json::{json, Value};

#[path = "animation.rs"]
mod animation;
#[path = "glb.rs"]
pub mod glb;

pub const TAIL_ROWS: usize = 31;
pub const TAIL_COLUMNS: usize = 3;

const NECK: usize = 2;
const NECK_REST: [f32; 3] = [0.0, 0.5, 0.0];
const ROW_STEP: f32 = 0.025;
const COLUMN_STEP: f32 = 0.04;
const TAIL_BACK: f32 = -0.15;

/// The bone names of tail `A` or `B`, in row order, as the `bones` of a cloth piece.
pub fn tail_bones(tail: char) -> Vec<String> {
    (0..TAIL_ROWS)
        .flat_map(|row| (0..TAIL_COLUMNS).map(move |column| format!("Tail{tail}_{row}_{column}")))
        .collect()
}

pub fn cloth_character() -> Vec<u8> {
    let mut nodes = vec![
        json!({ "name": "Root", "children": [1] }),
        json!({ "name": "Torso", "translation": [0.0, 1.0, 0.0], "children": [NECK] }),
        json!({ "name": "Neck", "translation": NECK_REST, "children": [] }),
    ];
    for (tail, first_x) in [('A', -0.1_f32), ('B', 0.02)] {
        for (index, name) in tail_bones(tail).into_iter().enumerate() {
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
