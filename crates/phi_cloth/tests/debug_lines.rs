//! The debug view draws the edges of each piece of cloth, with the pinned rows in their own
//! colour.

mod support;

use std::collections::BTreeMap;

use phi_core::{Color, Vec3, World};
use phi_physics::PhysicsSettings;
use phi_scene::{ClothBody, DebugLines};

use support::cloth_app::{app, named, DT, PINNED_ROWS};
use support::cloth_character::{TAIL_COLUMNS, TAIL_ROWS};

/// The edges of a grid: in each row, and between the rows in each column.
fn edges(rows: usize, columns: usize) -> usize {
    rows * (columns - 1) + (rows - 1) * columns
}

/// Each line, with the colour that it has in the debug view.
fn lines_by_colour(world: &World) -> BTreeMap<[u32; 4], Vec<(Vec3, Vec3)>> {
    let lines = world.get_resource::<DebugLines>().expect("debug lines");
    let mut colours: BTreeMap<[u32; 4], Vec<(Vec3, Vec3)>> = BTreeMap::new();
    for line in &lines.lines_3d {
        let key = line.color.to_array().map(f32::to_bits);
        colours.entry(key).or_default().push((line.start, line.end));
    }
    colours
}

/// The light colour of the pinned rows, and the dark colour of the free rows.
fn pinned_and_free() -> [Color; 2] {
    [[220, 240, 140], [140, 160, 80]].map(|rgb: [u8; 3]| {
        let [red, green, blue] = rgb.map(|channel| f32::from(channel) / 255.0);
        Color::from_srgba(red, green, blue, 1.0)
    })
}

#[test]
fn the_debug_view_draws_the_edges_of_both_tails_with_the_pinned_rows_in_their_own_colour() {
    let mut app = app("walk", |_| {});
    app.world
        .get_resource_mut::<PhysicsSettings>()
        .unwrap()
        .debug_view = true;
    app.step_frames(20, DT);

    let colours = lines_by_colour(&app.world);
    let [pinned_colour, free_colour] =
        pinned_and_free().map(|colour| colour.to_array().map(f32::to_bits));
    assert_eq!(colours.len(), 2);
    let pinned_lines = &colours[&pinned_colour];
    let free_lines = &colours[&free_colour];
    let pinned = edges(PINNED_ROWS, TAIL_COLUMNS);
    let all = edges(TAIL_ROWS, TAIL_COLUMNS);
    assert_eq!(pinned_lines.len(), 2 * pinned);
    assert_eq!(free_lines.len(), 2 * (all - pinned));

    let body = app
        .world
        .get_component::<ClothBody>(named(&app.world, "Body"))
        .unwrap();
    let in_entries = |particle: &Vec3, pinned_only: bool| {
        body.pieces.iter().any(|entry| {
            let end = if pinned_only {
                entry.pins.len()
            } else {
                entry.positions.len()
            };
            entry.positions[..end].contains(particle)
        })
    };
    for (start, end) in pinned_lines {
        assert!(
            in_entries(start, true) && in_entries(end, true),
            "{start} {end}"
        );
    }
    for (start, end) in free_lines {
        assert!(in_entries(start, false) && in_entries(end, false));
        assert!(
            !in_entries(start, true) || !in_entries(end, true),
            "{start} {end}"
        );
    }
    for (start, end) in pinned_lines.iter().chain(free_lines) {
        assert!(start.distance(*end) < 0.1, "{start} {end}");
    }
}
