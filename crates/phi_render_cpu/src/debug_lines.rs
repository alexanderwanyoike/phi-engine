use phi_render::{debug_line_vertices, srgb_byte, FrameDesc};
use tiny_skia::{Color, Paint, PathBuilder, Pixmap, Stroke, Transform};

use crate::clip::clip_line;

/// Draws the debug lines of the frame on the output picture with aliased hairlines, as the line
/// list of Full and Standard.
pub(crate) fn draw(picture: &mut Pixmap, frame: &FrameDesc) {
    let (width, height) = (picture.width() as f32, picture.height() as f32);
    // A width of 0 gives the one-pixel hairline of tiny-skia, with no stroker.
    let stroke = Stroke {
        width: 0.0,
        ..Stroke::default()
    };
    for line in debug_line_vertices(frame, (picture.width(), picture.height())).chunks_exact(2) {
        let Some(ends) = clip_line(line[0].position, line[1].position) else {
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
        let mut color = Color::from_rgba8(srgb_byte(r), srgb_byte(g), srgb_byte(b), u8::MAX);
        color.set_alpha(a);
        paint.set_color(color);
        picture.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
    }
}
