use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::{RenderInfo, RenderLevel};

/// Statistics of the active renderer, with no GPU types.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FrameStats {
    /// Frames per second, or zero before a frame interval is available.
    pub fps: f32,
    /// Wall time in milliseconds from the start of CPU frame work to submission and presentation.
    /// The value excludes an explicit frame-limit wait, but can include driver waits.
    pub cpu_frame_ms: f32,
    pub level: RenderLevel,
    pub adapter: String,
    /// Pipelines that the renderer made after its initial warm-up.
    pub pipelines_made_during_play: u64,
}

impl FrameStats {
    /// Starts the statistics of a renderer before it has drawn a frame.
    pub fn new(info: RenderInfo) -> Self {
        Self {
            fps: 0.0,
            cpu_frame_ms: 0.0,
            level: info.level,
            adapter: info.adapter,
            pipelines_made_during_play: 0,
        }
    }

    /// Records the real frame interval and CPU frame time, without game-time clamping.
    pub fn record_timing(&mut self, interval: Duration, cpu_time: Duration) {
        self.fps = if interval.is_zero() {
            0.0
        } else {
            1.0 / interval.as_secs_f32()
        };
        self.cpu_frame_ms = cpu_time.as_secs_f32() * 1000.0;
    }
}
