//! The frame description of a project app, which the window hosts draw.

use std::path::Path;

use phi_engine::render::FrameDesc;
use phi_engine::ui::UiDrawList;
use phi_engine::LoadedProject;

#[test]
fn each_tick_of_a_project_app_writes_the_frame_with_the_interface_of_the_tick() {
    let lampwarden = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/lampwarden");
    let project = LoadedProject::load(lampwarden).expect("the example loads");
    let mut app = project.build_app(true).expect("the app builds");
    app.startup();
    app.step_frames(2, 1.0 / 60.0);

    let frame = app
        .world
        .get_resource::<FrameDesc>()
        .expect("the tick wrote the frame");
    let draw_list = app.world.get_resource::<UiDrawList>().expect("a draw list");
    assert!(!draw_list.layers.is_empty(), "the title menu has no layer");
    assert_eq!(&frame.ui.draw_list, draw_list);
}

#[test]
fn the_engine_facade_keeps_the_frame_presentation_type() {
    use phi_engine::render::FramePresentation;

    let outcome: phi_render::FramePresentation = FramePresentation::Submitted;
    assert_eq!(outcome, phi_render::FramePresentation::Submitted);
}

#[test]
fn frame_extraction_copies_debug_lines_only_when_present() {
    use phi_core::{Color, Vec3, World};
    use phi_scene::{DebugLine3D, DebugLines};

    let mut world = World::new();
    assert!(FrameDesc::extract(&world).debug_lines.lines_3d.is_empty());

    let line = DebugLine3D {
        start: Vec3::ZERO,
        end: Vec3::X,
        color: Color::WHITE,
    };
    world.insert_resource(DebugLines {
        lines_3d: vec![line],
        ..DebugLines::default()
    });
    assert_eq!(FrameDesc::extract(&world).debug_lines.lines_3d, [line]);
}
