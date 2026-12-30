use phi_core::World;
use phi_scene::{ClothBody, ClothBodyPiece, DebugLine3D, DebugLines};

use crate::cloth_edge::ClothEdge;

/// A line for each edge of the grid of each entry, between its particles after the last step.
pub(crate) fn add_cloth_lines(world: &World, lines: &mut DebugLines) {
    for (_, body) in world.query::<ClothBody>() {
        for entry in &body.pieces {
            add_entry_lines(entry, lines);
        }
    }
}

fn add_entry_lines(entry: &ClothBodyPiece, lines: &mut DebugLines) {
    let columns = entry.columns as usize;
    let particles = &entry.positions;
    // The pins are the first whole rows, so the last particle of an edge tells if it is pinned.
    let pinned = entry.pins.len();
    let mut add = |from: usize, to: usize| {
        let edge = if to < pinned {
            ClothEdge::Pinned
        } else {
            ClothEdge::Free
        };
        lines.lines_3d.push(DebugLine3D {
            start: particles[from],
            end: particles[to],
            color: edge.colour(),
        });
    };
    for index in 0..particles.len() {
        if (index + 1) % columns != 0 {
            add(index, index + 1);
        }
        if index + columns < particles.len() {
            add(index, index + columns);
        }
    }
}
