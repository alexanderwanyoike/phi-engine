use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::{RenderInfo, RenderLevel};

/// Statistics of the active renderer, with no GPU types.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FrameStats {
    /// Frames per second, or zero before a frame interval is available.
    pub fps: f32,
    /// CPU frame work in milliseconds. Excludes the frame limit, surface acquire and present.
    pub cpu_frame_ms: f32,
    pub level: RenderLevel,
    pub adapter: String,
    #[serde(default)]
    pub msaa4_available: bool,
    #[serde(default)]
    pub ambient_occlusion_available: bool,
    /// Render pipeline creations observed after initial warm-up.
    pub pipelines_made_during_play: u64,
    /// The largest width or height of a texture on the GPU. Basic has no GPU textures.
    #[serde(default)]
    pub max_texture_size: Option<u32>,
}

impl FrameStats {
    /// Starts the statistics of a renderer before it has drawn a frame.
    pub fn new(info: RenderInfo) -> Self {
        Self {
            fps: 0.0,
            cpu_frame_ms: 0.0,
            level: info.level,
            adapter: if info.adapter.trim().is_empty() {
                "Unavailable".to_owned()
            } else {
                info.adapter
            },
            msaa4_available: false,
            ambient_occlusion_available: false,
            pipelines_made_during_play: 0,
            max_texture_size: None,
        }
    }

    /// Records the real frame interval and CPU frame time, without game-time clamping.
    pub fn record_timing(&mut self, interval: Duration, cpu_time: Duration) {
        if !interval.is_zero() {
            self.fps = 1.0 / interval.as_secs_f32();
        }
        self.cpu_frame_ms = cpu_time.as_secs_f32() * 1000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hidden_adapter_name_is_reported_as_unavailable() {
        let stats = FrameStats::new(RenderInfo {
            level: RenderLevel::Full,
            adapter: String::new(),
        });
        assert_eq!(stats.adapter, "Unavailable");
    }

    #[test]
    fn the_first_frame_after_restore_keeps_the_last_measured_rate() {
        let mut stats = FrameStats::new(RenderInfo {
            level: RenderLevel::Standard,
            adapter: "Test GPU".to_owned(),
        });
        stats.record_timing(Duration::from_millis(20), Duration::from_millis(2));
        stats.record_timing(Duration::ZERO, Duration::from_millis(3));
        assert_eq!(stats.fps, 50.0);
        assert_eq!(stats.cpu_frame_ms, 3.0);
    }

    #[test]
    fn timing_uses_the_frame_interval_and_cpu_work_not_game_time() {
        let mut stats = FrameStats::new(RenderInfo {
            level: RenderLevel::Standard,
            adapter: "Test GPU".to_owned(),
        });
        stats.record_timing(Duration::from_millis(40), Duration::from_millis(12));
        assert_eq!(stats.fps, 25.0);
        assert_eq!(stats.cpu_frame_ms, 12.0);
    }
}
