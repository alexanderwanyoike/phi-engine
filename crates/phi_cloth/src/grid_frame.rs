use glam::{Mat3, Vec3};

/// Below this part of the product of the two lengths, the cross product of the row and the column
/// directions is too short to give an axis.
const PARALLEL: f32 = 1.0e-12;

/// The frame of the particle `index` of a grid with `columns` columns and `count` particles, from
/// `place` of its neighbours: the row direction, the cross product of the row and the column
/// directions, and the cross product of these two. `None` for a direction of length 0, two
/// parallel directions or a value that is not finite.
pub(crate) fn grid_frame(
    index: usize,
    columns: usize,
    count: usize,
    place: impl Fn(usize) -> Vec3,
) -> Option<Mat3> {
    let (row, column) = (index / columns, index % columns);
    let next_row = if index + columns < count {
        index + columns
    } else {
        index
    };
    let row_before = if row > 0 { index - columns } else { index };
    let next_column = if column + 1 < columns {
        index + 1
    } else {
        index
    };
    let column_before = if column > 0 { index - 1 } else { index };
    let along = place(next_row) - place(row_before);
    let across = place(next_column) - place(column_before);
    let normal = along.cross(across);
    let shortest = along.length_squared() * across.length_squared() * PARALLEL;
    // A value that is not finite fails the comparison too.
    if !(normal.length_squared() > shortest) || !normal.is_finite() {
        return None;
    }
    let along = along.normalize();
    let normal = normal.normalize();
    Some(Mat3::from_cols(along, normal, along.cross(normal)))
}
