use crate::control_parts::part_size;
use crate::taffy_style::style_of;
use crate::ElementProps;

/// True if an element gets the same size and place with the properties `after` as with the
/// properties `before`. Then a change from `before` to `after` changes only the draw list, as a
/// new value or colour does.
///
/// The layout reads only the taffy style and the value part of an element, the text, font and
/// size of a text, the options, selected option and font of a choice, and the anchor, offset and
/// visibility of a layer. The styles and parts are compared at scale 1, because they are linear
/// in the scale.
pub(crate) fn same_layout(before: &ElementProps, after: &ElementProps) -> bool {
    let same_own_inputs = match (before, after) {
        (ElementProps::Layer(before), ElementProps::Layer(after)) => {
            before.anchor == after.anchor
                && before.offset == after.offset
                && before.visible == after.visible
        }
        (ElementProps::Text(before), ElementProps::Text(after)) => {
            before.content == after.content
                && before.font == after.font
                && before.size == after.size
        }
        (ElementProps::Choice(before), ElementProps::Choice(after)) => {
            before.options == after.options
                && before.selected == after.selected
                && before.font == after.font
        }
        _ => true,
    };
    same_own_inputs
        && style_of(before, 1.0) == style_of(after, 1.0)
        && part_size(before, 1.0) == part_size(after, 1.0)
}
