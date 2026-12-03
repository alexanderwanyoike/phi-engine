//! SPIKE (renderer choice spike, never merged): adapter choice, a saved Vulkan pipeline cache
//! and the GPU time of each pass, all set by environment variables.
//!
//! - `PHI_SPIKE_BACKEND`: `vulkan`, `gl` or `all` (default: the wgpu default backends).
//! - `PHI_SPIKE_ADAPTER`: a part of the adapter name, such as `NVIDIA` or `Intel`. Without it,
//!   wgpu chooses with `PowerPreference::HighPerformance`, as Phi does today.
//! - `PHI_SPIKE_PIPELINE_CACHE`: a file for the wgpu pipeline cache (Vulkan only).
//! - `PHI_SPIKE_PRESENT`: `fifo`, `mailbox`, `immediate` or `auto-novsync` for a window.

#[cfg(feature = "gpu")]
#[cfg(not(target_arch = "wasm32"))]
use std::sync::OnceLock;

#[cfg(feature = "gpu")]
pub use wgpu::SubmissionIndex;

#[cfg(feature = "gpu")]
mod gpu_parts {
    use super::*;
pub(crate) fn backends() -> wgpu::Backends {
    match std::env::var("PHI_SPIKE_BACKEND").as_deref() {
        Ok("vulkan") => wgpu::Backends::VULKAN,
        Ok("gl") => wgpu::Backends::GL,
        Ok("all") => wgpu::Backends::all(),
        _ => wgpu::InstanceDescriptor::default().backends,
    }
}

pub(crate) fn instance() -> wgpu::Instance {
    wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: backends(),
        ..Default::default()
    })
}

/// Logs every adapter that the instance sees, so each run records the GPU choice.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn log_adapters(instance: &wgpu::Instance) {
    for adapter in instance.enumerate_adapters(backends()) {
        let info = adapter.get_info();
        tracing::info!(
            target: "phi_spike",
            name = %info.name,
            backend = ?info.backend,
            device_type = ?info.device_type,
            driver = %info.driver,
            driver_info = %info.driver_info,
            "spike: adapter seen"
        );
    }
}

/// The adapter that `PHI_SPIKE_ADAPTER` names, or `None` to use the normal request.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn named_adapter(
    instance: &wgpu::Instance,
    surface: Option<&wgpu::Surface<'_>>,
) -> Option<wgpu::Adapter> {
    let wanted = std::env::var("PHI_SPIKE_ADAPTER").ok()?;
    instance
        .enumerate_adapters(backends())
        .into_iter()
        .find(|adapter| {
            adapter.get_info().name.contains(&wanted)
                && surface.map_or(true, |surface| adapter.is_surface_supported(surface))
        })
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn named_adapter(
    _instance: &wgpu::Instance,
    _surface: Option<&wgpu::Surface<'_>>,
) -> Option<wgpu::Adapter> {
    None
}

pub(crate) fn log_chosen(adapter: &wgpu::Adapter, how: &str) {
    let info = adapter.get_info();
    tracing::info!(
        target: "phi_spike",
        name = %info.name,
        backend = ?info.backend,
        device_type = ?info.device_type,
        driver = %info.driver,
        driver_info = %info.driver_info,
        timestamps = adapter.features().contains(wgpu::Features::TIMESTAMP_QUERY),
        timestamps_in_encoders =
            adapter.features().contains(wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS),
        pipeline_cache = adapter.features().contains(wgpu::Features::PIPELINE_CACHE),
        how,
        "spike: adapter chosen"
    );
}

/// The features that the spike asks for when the adapter has them.
pub(crate) fn features(adapter: &wgpu::Adapter) -> wgpu::Features {
    adapter.features()
        & (wgpu::Features::TIMESTAMP_QUERY
            | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS
            | wgpu::Features::PIPELINE_CACHE)
}

pub(crate) fn present_mode() -> wgpu::PresentMode {
    match std::env::var("PHI_SPIKE_PRESENT").as_deref() {
        Ok("fifo") => wgpu::PresentMode::Fifo,
        Ok("mailbox") => wgpu::PresentMode::Mailbox,
        Ok("immediate") => wgpu::PresentMode::Immediate,
        Ok("auto-novsync") => wgpu::PresentMode::AutoNoVsync,
        _ => wgpu::PresentMode::AutoVsync,
    }
}

#[cfg(not(target_arch = "wasm32"))]
static PIPELINE_CACHE: OnceLock<Option<&'static wgpu::PipelineCache>> = OnceLock::new();

/// Loads the saved pipeline cache of the process, once, for the first device.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn load_pipeline_cache(device: &wgpu::Device) {
    let Ok(path) = std::env::var("PHI_SPIKE_PIPELINE_CACHE") else {
        return;
    };
    if !device.features().contains(wgpu::Features::PIPELINE_CACHE) {
        tracing::warn!(target: "phi_spike", "spike: the device has no pipeline cache");
        return;
    }
    let data = std::fs::read(&path).ok();
    tracing::info!(
        target: "phi_spike",
        bytes = data.as_ref().map_or(0, Vec::len),
        "spike: pipeline cache loaded"
    );
    // SAFETY: the data comes only from an earlier get_data of this spike.
    let cache = unsafe {
        device.create_pipeline_cache(&wgpu::PipelineCacheDescriptor {
            label: Some("phi_spike_pipeline_cache"),
            data: data.as_deref(),
            fallback: true,
        })
    };
    let _ = PIPELINE_CACHE.set(Some(Box::leak(Box::new(cache))));
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn load_pipeline_cache(_device: &wgpu::Device) {}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn pipeline_cache() -> Option<&'static wgpu::PipelineCache> {
    PIPELINE_CACHE.get().copied().flatten()
}

/// The web has no pipeline cache.
#[cfg(target_arch = "wasm32")]
pub(crate) fn pipeline_cache() -> Option<&'static wgpu::PipelineCache> {
    None
}

/// Saves the pipeline cache to the file of `PHI_SPIKE_PIPELINE_CACHE`.
pub fn save_pipeline_cache() {
    #[cfg(not(target_arch = "wasm32"))]
    if let (Some(cache), Ok(path)) = (
        pipeline_cache(),
        std::env::var("PHI_SPIKE_PIPELINE_CACHE"),
    ) {
        if let Some(data) = cache.get_data() {
            tracing::info!(target: "phi_spike", bytes = data.len(), "spike: pipeline cache saved");
            let _ = std::fs::write(path, data);
        }
    }
}

}
#[cfg(feature = "gpu")]
pub(crate) use gpu_parts::*;
#[cfg(feature = "gpu")]
pub use gpu_parts::save_pipeline_cache;

/// The GPU time of each pass of one frame, in milliseconds.
#[derive(Debug, Clone, Default)]
pub struct PassTimes {
    pub passes: Vec<(String, f64)>,
}

impl PassTimes {
    #[cfg(feature = "gpu")]
    pub(crate) fn from_results(results: &[wgpu_profiler::GpuTimerQueryResult]) -> Self {
        let mut passes = Vec::new();
        for result in results {
            if let Some(time) = &result.time {
                passes.push((result.label.clone(), (time.end - time.start) * 1000.0));
            }
        }
        Self { passes }
    }

    /// The time of the "frame" scope, from before the first pass to after the last pass.
    pub fn from_cpu(times: &crate::spike_cpu::CpuFrameTimes) -> Self {
        let passes = vec![
            ("cpu_geometry".to_owned(), times.geometry_ms),
            ("cpu_raster".to_owned(), times.raster_ms),
            ("cpu_post".to_owned(), times.post_ms),
            ("cpu_ui".to_owned(), times.ui_ms),
            ("cpu_present".to_owned(), times.present_ms),
            (
                "frame".to_owned(),
                times.geometry_ms + times.raster_ms + times.post_ms + times.ui_ms + times.present_ms,
            ),
        ];
        Self { passes }
    }

    pub fn total(&self) -> Option<f64> {
        self.passes
            .iter()
            .find(|(label, _)| label == "frame")
            .map(|(_, ms)| *ms)
    }
}
