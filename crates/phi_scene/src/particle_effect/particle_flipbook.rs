use serde::Deserialize;

/// The frames of an image in a grid of `columns` by `rows`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParticleFlipbook {
    pub columns: u32,
    pub rows: u32,
    pub(crate) frames: Option<u32>,
    /// With no rate, the frames play once over the life of the particle.
    pub fps: Option<f32>,
    #[serde(default)]
    pub start_frame: u32,
    #[serde(default)]
    pub random_start: bool,
}

impl ParticleFlipbook {
    /// The given frame count, or all cells of the grid.
    pub fn frames(&self) -> u32 {
        self.frames
            .unwrap_or(self.columns.saturating_mul(self.rows))
    }
}
