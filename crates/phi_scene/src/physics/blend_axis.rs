/// Blends one axis of a position. An axis that does not move keeps its exact value.
pub(super) fn blend_axis(previous: f32, current: f32, fraction: f32) -> f32 {
    if previous == current {
        current
    } else {
        previous * (1.0 - fraction) + current * fraction
    }
}
