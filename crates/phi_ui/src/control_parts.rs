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

/// The size in physical pixels of the value part of a control: the part after its label
/// that shows its value. Other elements have no value part.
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

/// The line that the centre of the thumb of a slider moves on: its start and its length in
/// physical pixels. The thumb stays in the value part at each end.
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
