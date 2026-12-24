//! The debug lines of a frame in clip space.

use phi_core::{Color, Vec2, Vec3, Vec4, World};
use phi_render::{debug_line_vertices, DebugLineVertex, FrameDesc};
use phi_scene::{Camera2D, Camera3D, CameraClear, DebugLine2D, DebugLine3D, DebugLines};

const RED: Color = Color::rgb(1.0, 0.0, 0.0);
const GREEN: Color = Color::rgb(0.0, 1.0, 0.0);
/// A target that is two times as wide as it is high.
const SIZE: (u32, u32) = (200, 100);

/// A frame with one 3D line and one 2D line, and a 2D camera at (2, 1).
fn frame(half_height: f32) -> FrameDesc {
    let mut world = World::new();
    world.insert_resource(Camera2D {
        position: Vec2::new(2.0, 1.0),
        half_height,
        clear: CameraClear::Color(Color::BLACK),
        layers: Default::default(),
    });
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 0.0, 5.0),
        target: Vec3::ZERO,
        up: Vec3::Y,
        fov_y_degrees: 60.0,
        near: 0.1,
        far: 100.0,
        layers: Default::default(),
    });
    world.insert_resource(DebugLines {
        lines_2d: vec![DebugLine2D {
            start: Vec2::new(2.0, 1.0),
            end: Vec2::new(6.0, 3.0),
            color: RED,
        }],
        lines_3d: vec![DebugLine3D {
            start: Vec3::ZERO,
            end: Vec3::X,
            color: GREEN,
        }],
    });
    FrameDesc::extract(&world)
}

fn vertex(position: Vec4, color: Color) -> DebugLineVertex {
    DebugLineVertex { position, color }
}

#[test]
fn the_3d_lines_use_the_3d_camera_and_the_2d_lines_use_the_2d_camera() {
    let frame = frame(2.0);
    let projection = frame.camera_3d.view_projection(2.0);

    assert_eq!(
        debug_line_vertices(&frame, SIZE),
        vec![
            vertex(projection * Vec4::W, GREEN),
            vertex(projection * Vec3::X.extend(1.0), GREEN),
            vertex(Vec4::new(0.0, 0.0, 0.0, 1.0), RED),
            vertex(Vec4::new(1.0, 1.0, 0.0, 1.0), RED),
        ]
    );
}

#[test]
fn a_2d_line_uses_the_smallest_half_height_of_the_2d_view() {
    let vertices = debug_line_vertices(&frame(0.1), SIZE);

    assert_eq!(vertices[3], vertex(Vec4::new(4.0, 4.0, 0.0, 1.0), RED));
}
