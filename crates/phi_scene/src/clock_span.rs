/// The clock move of one clip in one fixed step. `start` is the time before the step, limited to
/// the clip length, and `end` the stored time after it, so the next span starts where this one
/// ended.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClockSpan {
    pub start: f32,
    pub end: f32,
    /// The number of times a looped clip passed its end in this step.
    pub wraps: u32,
    /// A clip that does not loop reached its end in this step.
    pub reached_end: bool,
}
