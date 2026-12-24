use glam::Vec4;
use phi_render::{debug_line_vertices, srgb_byte, FrameDesc};
use tiny_skia::{Paint, PathBuilder, Pixmap, Stroke, Transform};

/// Draws the debug lines of the frame on the output picture with aliased strokes of one pixel,
/// as the line list of Full and Standard.
pub(crate) fn draw(picture: &mut Pixmap, frame: &FrameDesc) {
    let (width, height) = (picture.width() as f32, picture.height() as f32);
    let stroke = Stroke::default();
    for line in debug_line_vertices(frame, (picture.width(), picture.height())).chunks_exact(2) {
        let Some(ends) = clip_depth(line[0].position, line[1].position) else {
            continue;
        };
        let [start, end] = ends.map(|clip| {
            let ndc = clip.truncate().truncate() / clip.w;
            ((ndc.x + 1.0) * 0.5 * width, (1.0 - ndc.y) * 0.5 * height)
        });
        let mut path = PathBuilder::new();
        path.move_to(start.0, start.1);
        path.line_to(end.0, end.1);
        let Some(path) = path.finish() else {
            continue;
        };
        let [r, g, b, a] = line[0].color.to_array();
        let mut paint = Paint {
            anti_alias: false,
            ..Paint::default()
        };
        paint.set_color_rgba8(srgb_byte(r), srgb_byte(g), srgb_byte(b), unit_byte(a));
        picture.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
}

/// Cuts the line at the near and the far plane in clip space, with zero-to-one depth, as the GPU
/// does. The pixel bounds of the picture cut the rest.
fn clip_depth(mut start: Vec4, mut end: Vec4) -> Option<[Vec4; 2]> {
    let planes: [fn(Vec4) -> f32; 2] = [|clip| clip.z, |clip| clip.w - clip.z];
    for distance in planes {
        let (from_start, from_end) = (distance(start), distance(end));
        if from_start < 0.0 && from_end < 0.0 {
            return None;
        }
        if from_start < 0.0 {
            start = start.lerp(end, from_start / (from_start - from_end));
        } else if from_end < 0.0 {
            end = end.lerp(start, from_end / (from_end - from_start));
        }
    }
    Some([start, end])
}

fn unit_byte(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0).round() as u8
}
