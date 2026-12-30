//! Basic draws the debug lines that Full and Standard draw.

use phi_core::{Color, Vec3, World};
use phi_render::FrameDesc;
use phi_render_cpu::CpuRenderer;
use phi_scene::{Camera2D, Camera3D, CameraClear, DebugLine3D};

const SIZE: u32 = 128;

/// A black frame from a 3D camera at (0, 0, 5) that looks at the origin.
fn frame(far: f32) -> FrameDesc {
    let mut world = World::new();
    world.insert_resource(Camera2D {
        clear: CameraClear::Color(Color::BLACK),
        ..Default::default()
    });
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 0.0, 5.0),
        target: Vec3::ZERO,
        fov_y_degrees: 60.0,
        far,
        ..Default::default()
    });
    FrameDesc::extract(&world)
}

/// Draws the frame and tells whether a row has a white pixel at the middle column.
fn draw(frame: &FrameDesc) -> impl Fn(u32) -> bool {
    let mut renderer = CpuRenderer::new(SIZE, SIZE).expect("CPU renderer");
    renderer
        .render(frame, None)
        .expect("frame with a debug line");
    let pixels = renderer.rgba().to_vec();
    move |row| {
        (SIZE / 2 - 1..=SIZE / 2).any(|column| {
            let index = 4 * (row * SIZE + column) as usize;
            pixels[index..index + 3]
                .iter()
                .all(|&channel| channel > 200)
        })
    }
}

#[test]
fn basic_draws_only_the_part_of_a_3d_line_in_front_of_the_camera() {
    let mut frame = frame(200.0);
    // The line starts below the middle of the view and ends behind the camera, so its visible
    // part goes down from the start to the bottom edge.
    frame.debug_lines.lines_3d.push(DebugLine3D {
        start: Vec3::new(0.0, -1.0, 0.0),
        end: Vec3::new(0.0, -1.0, 20.0),
        color: Color::WHITE,
    });
    let lit = draw(&frame);

    assert!(lit(SIZE - 8), "the part in front of the camera is missing");
    assert!(
        !lit(SIZE / 2),
        "the part behind the camera is drawn above the start"
    );
}

#[test]
fn basic_draws_no_part_of_a_3d_line_past_the_far_plane() {
    let mut frame = frame(4.0);
    // The line starts 2 units in front of the camera and goes away from it, past the far plane
    // at 4 units. The part past the far plane is nearer to the middle of the view.
    frame.debug_lines.lines_3d.push(DebugLine3D {
        start: Vec3::new(0.0, -1.0, 3.0),
        end: Vec3::new(0.0, -1.0, -20.0),
        color: Color::WHITE,
    });
    let lit = draw(&frame);

    assert!(lit(SIZE - 20), "the part before the far plane is missing");
    assert!(!lit(SIZE / 2 + 10), "the part past the far plane is drawn");
}
