use cosmic_text::{Color, SwashCache};
use phi_render::UiFrameDesc;
use phi_ui::{ShapeKind, UiColor, UiFonts, UiShape};
use tiny_skia::{FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform};

use crate::{
    paths::{polygon, rounded_rect},
    CpuRenderError,
};

pub(crate) fn draw(
    picture: &mut Pixmap,
    ui: &UiFrameDesc,
    mut fonts: Option<&mut UiFonts>,
    cache: &mut SwashCache,
) -> Result<(), CpuRenderError> {
    let mut result = Ok(());
    for (layer, texts) in ui.layers() {
        for shape in layer.shapes() {
            draw_shape(picture, shape);
        }
        for area in &layer.texts {
            let Some(fonts) = fonts.as_deref_mut() else {
                result = result.and(Err(CpuRenderError::NoFonts));
                break;
            };
            let Some(buffer) = texts.get(&area.element) else {
                result = result.and(Err(CpuRenderError::MissingText(area.element)));
                continue;
            };
            let color = glyph_color(area.color);
            for run in buffer.layout_runs() {
                for glyph in run.glyphs {
                    let physical = glyph.physical((area.rect.x, area.rect.y + run.line_y), 1.0);
                    let glyph_color = glyph.color_opt.unwrap_or(color);
                    cache.with_pixels(
                        fonts.system_mut(),
                        physical.cache_key,
                        glyph_color,
                        |x, y, pixel| {
                            let alpha = pixel.a() as f32 / 255.0 * glyph_color.a() as f32 / 255.0;
                            blend(picture, physical.x + x, physical.y + y, pixel, alpha);
                        },
                    );
                }
            }
        }
    }
    result
}

fn draw_shape(picture: &mut Pixmap, shape: &UiShape) {
    let r = shape.rect;
    if r.width <= 0.0 || r.height <= 0.0 {
        return;
    }
    let Some(rect) = Rect::from_xywh(r.x, r.y, r.width, r.height) else {
        return;
    };
    let c = shape.color;
    let mut paint = Paint::default();
    paint.set_color_rgba8(byte(c.r), byte(c.g), byte(c.b), byte(c.a));
    paint.anti_alias = true;
    let (cx, cy) = (
        rect.x() + rect.width() * 0.5,
        rect.y() + rect.height() * 0.5,
    );
    let (hx, hy) = (rect.width() * 0.5, rect.height() * 0.5);
    let path = match shape.kind {
        ShapeKind::Rect | ShapeKind::Outline { .. } => {
            let mut path = PathBuilder::new();
            rounded_rect(&mut path, rect, shape.corner_radius);
            if let ShapeKind::Outline { width } = shape.kind {
                if let Some(inner) = Rect::from_xywh(
                    rect.x() + width,
                    rect.y() + width,
                    rect.width() - 2.0 * width,
                    rect.height() - 2.0 * width,
                ) {
                    if inner.width() > 0.0 && inner.height() > 0.0 {
                        rounded_rect(&mut path, inner, (shape.corner_radius - width).max(0.0));
                    }
                }
            }
            path.finish()
        }
        ShapeKind::Circle => PathBuilder::from_circle(cx, cy, hx.min(hy)),
        ShapeKind::Diamond => {
            polygon(&[(cx, cy - hy), (cx + hx, cy), (cx, cy + hy), (cx - hx, cy)])
        }
        ShapeKind::Triangle => polygon(&[(cx, cy - hy), (cx + hx, cy + hy), (cx - hx, cy + hy)]),
        ShapeKind::ArrowLeft => polygon(&[(cx - hx, cy), (cx + hx, cy + hy), (cx + hx, cy - hy)]),
        ShapeKind::ArrowRight => polygon(&[(cx + hx, cy), (cx - hx, cy - hy), (cx - hx, cy + hy)]),
        ShapeKind::Check => {
            let s = hx.min(hy);
            let mut path = PathBuilder::new();
            path.move_to(cx - 0.6 * s, cy + 0.05 * s);
            path.line_to(cx - 0.2 * s, cy + 0.45 * s);
            path.line_to(cx + 0.6 * s, cy - 0.45 * s);
            if let Some(path) = path.finish() {
                picture.stroke_path(
                    &path,
                    &paint,
                    &Stroke {
                        width: 0.32 * s,
                        line_cap: LineCap::Round,
                        line_join: LineJoin::Round,
                        ..Default::default()
                    },
                    Transform::identity(),
                    None,
                );
            }
            return;
        }
    };
    if let Some(path) = path {
        picture.fill_path(
            &path,
            &paint,
            FillRule::EvenOdd,
            Transform::identity(),
            None,
        );
    }
}

fn blend(picture: &mut Pixmap, x: i32, y: i32, color: Color, alpha: f32) {
    if x < 0 || y < 0 || x as u32 >= picture.width() || y as u32 >= picture.height() {
        return;
    }
    let index = (y as usize * picture.width() as usize + x as usize) * 4;
    let pixel = &mut picture.data_mut()[index..index + 4];
    for (dst, source) in pixel.iter_mut().zip([color.r(), color.g(), color.b()]) {
        *dst = (*dst as f32 * (1.0 - alpha) + source as f32 * alpha).round() as u8;
    }
}

fn byte(c: f32) -> u8 {
    (c.clamp(0.0, 1.0) * 255.0).round() as u8
}
fn glyph_color(c: UiColor) -> Color {
    Color::rgba(byte(c.r), byte(c.g), byte(c.b), byte(c.a))
}
