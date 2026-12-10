use crate::Interpolation;

/// An animation channel's key times in seconds and its file values.
/// Cubic spline values are ordered as the input tangent, value and output tangent of each key.
#[derive(Debug, Clone, PartialEq)]
pub struct Keyframes<T> {
    pub times: Vec<f32>,
    pub values: Vec<T>,
    pub interpolation: Interpolation,
}
