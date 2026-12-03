use phi_core::Vec2;

use crate::{ElementProps, UiRect};

/// The space between the label of a control and its value part, in UI units.
pub(crate) const LABEL_GAP: f32 = 24.0;
/// The side of the box of a toggle, in UI units.
const TOGGLE_BOX: f32 = 28.0;
/// The width of the edge of the box of a toggle, in UI units.
pub(crate) const BOX_EDGE: f32 = 3.0;
/// The space between the edge of the box of a toggle and its check mark, in UI units.
const CHECK_INSET: f32 = 4.0;
/// The diameter of the thumb of a slider, which is also the height of its value part, in UI units.
const THUMB: f32 = 24.0;
/// The height of the track of a slider, in UI units.
const TRACK_HEIGHT: f32 = 8.0;
/// The size of an arrow of a choice, in UI units.
const ARROW_WIDTH: f32 = 16.0;
const ARROW_HEIGHT: f32 = 20.0;
/// The space between an arrow of a choice and its option, in UI units.
const ARROW_GAP: f32 = 12.0;

/// The size in physical pixels of the value part of a control. The value part comes after the
/// label and shows the value. Other elements have no value part. The layout gives the size of the
/// value part of a choice with `choice_part_size`, because it needs the size of its options.
pub(crate) fn part_size(props: &ElementProps, scale: f32) -> Option<Vec2> {
    match props {
        ElementProps::Toggle(_) => Some(Vec2::splat(TOGGLE_BOX * scale)),
        ElementProps::Slider(slider) => Some(Vec2::new(slider.track_width, THUMB) * scale),
        _ => None,
    }
}

/// The check mark in the box of a toggle.
pub(crate) fn check_mark(part: UiRect, scale: f32) -> UiRect {
    let inset = (BOX_EDGE + CHECK_INSET) * scale;
    UiRect::new(
        part.x + inset,
        part.y + inset,
        part.width - 2.0 * inset,
        part.height - 2.0 * inset,
    )
}

/// The start and the length in physical pixels of the line that the centre of the thumb of a
/// slider moves on. The thumb stays in the value part at each end.
pub(crate) fn slider_line(part: UiRect) -> (f32, f32) {
    let thumb = part.height;
    (part.x + thumb / 2.0, (part.width - thumb).max(0.0))
}

/// The track, the filled part of the track and the thumb of a slider at a part of its line
/// from 0 to 1.
pub(crate) fn slider_shapes(part: UiRect, fraction: f32, scale: f32) -> [UiRect; 3] {
    let (start, length) = slider_line(part);
    let height = TRACK_HEIGHT * scale;
    let y = part.y + (part.height - height) / 2.0;
    let centre = start + fraction * length;
    [
        UiRect::new(start, y, length, height),
        UiRect::new(start, y, centre - start, height),
        UiRect::new(centre - part.height / 2.0, part.y, part.height, part.height),
    ]
}

/// The size of the value part of a choice. It holds the widest option, in physical pixels,
/// with an arrow and a gap on each side.
pub(crate) fn choice_part_size(widest: f32, line_height: f32, scale: f32) -> Vec2 {
    Vec2::new(
        widest.ceil() + 2.0 * arrow_zone(scale),
        line_height.max(ARROW_HEIGHT * scale),
    )
}

/// The width of an arrow of a choice and its gap, where a click selects the next option in the
/// direction of the arrow.
pub(crate) fn arrow_zone(scale: f32) -> f32 {
    (ARROW_WIDTH + ARROW_GAP) * scale
}

/// The left and the right arrows of a choice, at the ends of its value part.
pub(crate) fn choice_arrows(part: UiRect, scale: f32) -> [UiRect; 2] {
    let (width, height) = (ARROW_WIDTH * scale, ARROW_HEIGHT * scale);
    let y = part.y + (part.height - height) / 2.0;
    [
        UiRect::new(part.x, y, width, height),
        UiRect::new(part.x + part.width - width, y, width, height),
    ]
}

/// The selected option of a choice, in the middle of its value part.
pub(crate) fn choice_option(part: UiRect, text_width: f32, text_height: f32) -> UiRect {
    UiRect::new(
        part.x + (part.width - text_width) / 2.0,
        part.y + (part.height - text_height) / 2.0,
        text_width,
        text_height,
    )
}
