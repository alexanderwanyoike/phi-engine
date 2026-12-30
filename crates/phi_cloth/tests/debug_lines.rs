//! The debug view draws the edges of each piece of cloth, with the pinned rows in their own
//! colour.

mod support;

use std::collections::BTreeMap;

use phi_core::{Vec3, World};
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

#[test]
fn the_debug_view_draws_the_edges_of_both_tails_with_the_pinned_rows_in_their_own_colour() {
    let mut app = app("walk", |_| {});
    app.world
        .get_resource_mut::<PhysicsSettings>()
        .unwrap()
        .debug_view = true;
    app.step_frames(20, DT);

    let colours = lines_by_colour(&app.world);
    let mut counts: Vec<usize> = colours.values().map(Vec::len).collect();
    counts.sort_unstable();
    let pinned = edges(PINNED_ROWS, TAIL_COLUMNS);
    let all = edges(TAIL_ROWS, TAIL_COLUMNS);
    assert_eq!(counts, [2 * pinned, 2 * (all - pinned)]);

    let body = app
        .world
        .get_component::<ClothBody>(named(&app.world, "Body"))
        .unwrap();
    let particles: Vec<Vec3> = body
        .pieces
        .iter()
        .flat_map(|entry| entry.positions.iter().copied())
        .collect();
    for (start, end) in colours.values().flatten() {
        assert!(particles.contains(start) && particles.contains(end));
        assert!(start.distance(*end) < 0.1, "{start} {end}");
    }
}

#[test]
fn the_debug_view_off_draws_no_cloth() {
    let mut app = app("walk", |_| {});
    app.step_frames(20, DT);
    assert!(app.world.get_resource::<DebugLines>().is_none());
}
