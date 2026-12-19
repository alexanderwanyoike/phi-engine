use serde::Deserialize;

use super::field_checks::{at_least, at_most, between, field, more_than, Checked};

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

impl ParticleFlipbook {
    pub(crate) fn check(&self, path: &str) -> Checked {
        at_least(&field(path, "columns"), self.columns, 1)?;
        at_least(&field(path, "rows"), self.rows, 1)?;
        let cells = self.columns.saturating_mul(self.rows);
        between(&field(path, "frames"), self.frames(), 1, cells)?;
        if let Some(fps) = self.fps {
            more_than(&field(path, "fps"), fps, 0.0)?;
            at_most(&field(path, "fps"), fps, MAX_FPS)?;
        }
        between(
            &field(path, "start_frame"),
            self.start_frame,
            0,
            self.frames() - 1,
        )
    }
}

/// A higher rate shows no new frames, and a rate near `f32::MAX` makes the frame infinite.
const MAX_FPS: f32 = 1000.0;
