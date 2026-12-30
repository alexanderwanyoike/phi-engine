use std::sync::atomic::{AtomicU32, Ordering};

use phi_core::{App, Color, Vec2, Vec3, World};
use phi_scene::{DebugLine2D, DebugLine3D, DebugLineSource, DebugLines};

struct DebugViews {
    two: bool,
    three: bool,
}

fn lines_2d(world: &World) -> Option<DebugLines> {
    world.get_resource::<DebugViews>()?.two.then(|| DebugLines {
        lines_2d: vec![DebugLine2D {
            start: Vec2::ZERO,
            end: Vec2::ONE,
            color: Color::WHITE,
        }],
        ..DebugLines::default()
    })
}

fn lines_3d(world: &World) -> Option<DebugLines> {
    world
        .get_resource::<DebugViews>()?
        .three
        .then(|| DebugLines {
            lines_3d: vec![DebugLine3D {
                start: Vec3::ZERO,
                end: Vec3::ONE,
                color: Color::WHITE,
            }],
            ..DebugLines::default()
        })
}

/// The number of 2D and 3D lines in the next frame, or `None` without debug lines.
fn next_frame(app: &mut App, two: bool, three: bool) -> Option<(usize, usize)> {
    app.insert_resource(DebugViews { two, three });
    app.tick(1.0 / 60.0);
    let lines = app.world.get_resource::<DebugLines>()?;
    Some((lines.lines_2d.len(), lines.lines_3d.len()))
}

#[test]
fn two_sources_both_give_lines_and_a_source_that_stops_takes_only_its_lines_away() {
    let mut app = App::new();
    DebugLineSource::add(&mut app, lines_3d);
    DebugLineSource::add(&mut app, lines_2d);

    assert_eq!(next_frame(&mut app, true, true), Some((1, 1)));
    assert_eq!(
        next_frame(&mut app, true, true),
        Some((1, 1)),
        "the lines of the last frame are gone"
    );
    assert_eq!(next_frame(&mut app, false, true), Some((0, 1)));
    assert_eq!(next_frame(&mut app, true, false), Some((1, 0)));
    assert_eq!(next_frame(&mut app, false, false), None);
}

#[test]
fn two_sources_collect_their_lines_one_time_in_a_frame() {
    static CALLS: AtomicU32 = AtomicU32::new(0);
    fn count(_: &World) -> Option<DebugLines> {
        CALLS.fetch_add(1, Ordering::Relaxed);
        None
    }
    let mut app = App::new();
    DebugLineSource::add(&mut app, lines_3d);
    DebugLineSource::add(&mut app, count);

    app.tick(1.0 / 60.0);

    assert_eq!(CALLS.load(Ordering::Relaxed), 1);
}
