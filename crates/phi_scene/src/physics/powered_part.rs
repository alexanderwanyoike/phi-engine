use super::PoseOffset;

/// A started part that drives toward its clip pose. A part with no `PoweredPart` is limp.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PoweredPart {
    /// Above 0 and up to 1.
    pub strength: f32,
    pub offset: Option<PoseOffset>,
}
