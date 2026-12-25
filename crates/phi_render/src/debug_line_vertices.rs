use phi_core::{Color, Vec4};

use crate::FrameDesc;

/// One end of a debug line in clip space, with the linear colour of its line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DebugLineVertex {
    pub position: Vec4,
    pub color: Color,
}

/// The colour of the dark edge that keeps a bright line easy to see on a light scene.
pub const DEBUG_LINE_EDGE: Color = Color::BLACK;

/// The two ends of each debug line of the frame in clip space, for a target of `size` pixels.
/// A dark edge one pixel down and to the right comes before the lines.
/// The 3D lines use the main 3D camera, then the 2D lines use the main 2D camera with the half
/// height that the 2D view draws.
pub fn debug_line_vertices(frame: &FrameDesc, size: (u32, u32)) -> Vec<DebugLineVertex> {
    let aspect = size.0 as f32 / size.1.max(1) as f32;
    let projection = frame.camera_3d.view_projection(aspect);
    let camera = frame.camera_2d.drawn();
    let half_size = camera.half_size(size);
    let lines = &frame.debug_lines;
    let lines_3d = lines.lines_3d.iter().flat_map(|line| {
        [line.start, line.end].map(|point| DebugLineVertex {
            position: projection * point.extend(1.0),
            color: line.color,
        })
    });
    let lines_2d = lines.lines_2d.iter().flat_map(|line| {
        [line.start, line.end].map(|point| DebugLineVertex {
            position: ((point - camera.position) / half_size)
                .extend(0.0)
                .extend(1.0),
            color: line.color,
        })
    });
    let coloured: Vec<_> = lines_3d.chain(lines_2d).collect();
    // A pixel in clip space is a pixel in normalized device coordinates multiplied by w.
    let pixel = Vec4::new(
        2.0 / size.0.max(1) as f32,
        -2.0 / size.1.max(1) as f32,
        0.0,
        0.0,
    );
    // All edges come first, so that the edge of one line cannot cover the line of a neighbour.
    let edges = coloured.iter().map(|vertex| DebugLineVertex {
        position: vertex.position + pixel * vertex.position.w,
        color: DEBUG_LINE_EDGE,
    });
    edges.chain(coloured.iter().copied()).collect()
}
