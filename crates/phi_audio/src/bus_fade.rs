use serde::Serialize;

/// A bus volume that changes over time on the frame clock.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct BusFade {
    /// The volume at the end of the fade.
    pub to: f32,
    pub seconds_left: f32,
}
