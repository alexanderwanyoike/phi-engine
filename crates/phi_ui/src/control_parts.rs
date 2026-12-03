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

/// The size in physical pixels of the value part of a control: the part after its label
/// that shows its value. Other elements have no value part.
pub(crate) fn part_size(props: &ElementProps, scale: f32) -> Option<Vec2> {
    match props {
        ElementProps::Toggle(_) => Some(Vec2::splat(TOGGLE_BOX * scale)),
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
