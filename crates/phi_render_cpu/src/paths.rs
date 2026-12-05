use tiny_skia::{Path, PathBuilder, Rect};

pub(crate) fn polygon(points: &[(f32, f32)]) -> Option<Path> {
    let mut path = PathBuilder::new();
    let (&first, rest) = points.split_first()?;
    path.move_to(first.0, first.1);
    for &(x, y) in rest {
        path.line_to(x, y);
    }
    path.close();
    path.finish()
}

pub(crate) fn rounded_rect(path: &mut PathBuilder, rect: Rect, radius: f32) {
    let (left, top, right, bottom) = (rect.left(), rect.top(), rect.right(), rect.bottom());
    let r = radius.clamp(0.0, rect.width().min(rect.height()) * 0.5);
    if r == 0.0 {
        path.push_rect(rect);
        return;
    }
    const CIRCLE_BEZIER: f32 = 0.552_284_8;
    let c = r * CIRCLE_BEZIER;
    path.move_to(left + r, top);
    path.line_to(right - r, top);
    path.cubic_to(right - r + c, top, right, top + r - c, right, top + r);
    path.line_to(right, bottom - r);
    path.cubic_to(
        right,
        bottom - r + c,
        right - r + c,
        bottom,
        right - r,
        bottom,
    );
    path.line_to(left + r, bottom);
    path.cubic_to(left + r - c, bottom, left, bottom - r + c, left, bottom - r);
    path.line_to(left, top + r);
    path.cubic_to(left, top + r - c, left + r - c, top, left + r, top);
    path.close();
}
