//! The GPU adapter that all headless renderers in the process share, and the device that each renderer asks for.

#[cfg(not(target_arch = "wasm32"))]
use std::sync::{Arc, Mutex};

use phi_render::RenderLevel;

use crate::{RenderCaps, RenderError};

#[derive(Clone)]
pub(crate) struct HeadlessGpu {
    instance: wgpu::Instance,
    pub(crate) adapter: wgpu::Adapter,
    #[cfg(not(target_arch = "wasm32"))]
    poll_lock: Arc<Mutex<()>>,
}

impl HeadlessGpu {
    pub(crate) fn new(instance: wgpu::Instance, adapter: wgpu::Adapter) -> Self {
        Self {
            instance,
            adapter,
            #[cfg(not(target_arch = "wasm32"))]
            poll_lock: Arc::default(),
        }
    }

    pub(crate) fn poll_wait(&self) {
        // One poll can collect callbacks for another renderer. Complete that batch before
        // the next poll checks for device loss.
        #[cfg(not(target_arch = "wasm32"))]
        let _poll = self
            .poll_lock
            .lock()
            .expect("headless GPU poll lock poisoned");
        self.instance.poll_all(true);
    }
}

/// Gives the shared headless instance and adapter for the requested backends.
///
/// The process chooses it once, and each renderer makes its own device from
/// it. Separate instances on separate threads crash the Vulkan loader
/// 1.4.341 in `vkSetDebugUtilsObjectNameEXT`, and adapter requests on
/// separate threads at the same time failed in the wgpu 23 EGL back end with
/// `BadAccess` (see `tests/parallel_renderers.rs`). If the process finds
/// no adapter, it does not try again.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn headless_gpu(backends: wgpu::Backends) -> Option<&'static HeadlessGpu> {
    static PRIMARY: std::sync::OnceLock<Option<HeadlessGpu>> = std::sync::OnceLock::new();
    static GL: std::sync::OnceLock<Option<HeadlessGpu>> = std::sync::OnceLock::new();
    if backends.is_empty() {
        return None;
    }
    let cache = if backends.contains(wgpu::Backends::GL) {
        &GL
    } else {
        &PRIMARY
    };
    cache.get_or_init(|| choose_headless_gpu(backends)).as_ref()
}

/// A browser page has one thread, and `wgpu` types are not `Sync` there.
#[cfg(target_arch = "wasm32")]
pub(crate) fn headless_gpu(_backends: wgpu::Backends) -> Option<&'static HeadlessGpu> {
    thread_local! {
        static GPU: &'static Option<HeadlessGpu> =
            Box::leak(Box::new(choose_headless_gpu(wgpu::Backends::all())));
    }
    GPU.with(|gpu| gpu.as_ref())
}

#[cfg(all(test, not(target_arch = "wasm32")))]
pub(crate) fn headless_adapter(backends: wgpu::Backends) -> Option<&'static wgpu::Adapter> {
    headless_gpu(backends).map(|gpu| &gpu.adapter)
}

fn choose_headless_gpu(backends: wgpu::Backends) -> Option<HeadlessGpu> {
    let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
    descriptor.backends = backends;
    let instance = wgpu::Instance::new(descriptor);
    let adapter = pollster::block_on(instance.request_adapter(&preferred_adapter_options(None)))
        .or_else(|_| {
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::LowPower,
                compatible_surface: None,
                force_fallback_adapter: true,
                apply_limit_buckets: false,
            }))
        })
        .ok()?;
    Some(HeadlessGpu::new(instance, adapter))
}

pub(crate) fn preferred_adapter_options<'surface, 'window>(
    compatible_surface: Option<&'surface wgpu::Surface<'window>>,
) -> wgpu::RequestAdapterOptions<'surface, 'window> {
    wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface,
        force_fallback_adapter: false,
        apply_limit_buckets: false,
    }
}

/// Logs the GPU that a renderer uses.
pub(crate) fn log_adapter(adapter: &wgpu::Adapter, caps: &RenderCaps, renderer: &str) {
    let info = adapter.get_info();
    tracing::info!(
        level = ?caps.level,
        adapter = %info.name,
        backend = ?info.backend,
        "Initialized Phi {renderer} wgpu renderer"
    );
}

/// The device that a renderer asks for on this adapter.
pub(crate) fn device_descriptor(
    label: &'static str,
    caps: &RenderCaps,
) -> wgpu::DeviceDescriptor<'static> {
    tracing::debug!(adapter = %caps.adapter, level = ?caps.level, "Requesting GPU device");
    wgpu::DeviceDescriptor {
        label: Some(label),
        required_features: wgpu::Features::empty(),
        required_limits: caps.limits.clone(),
        experimental_features: wgpu::ExperimentalFeatures::disabled(),
        memory_hints: wgpu::MemoryHints::Performance,
        trace: wgpu::Trace::Off,
    }
}

/// The device limits that a renderer asks for on an adapter with these limits.
///
/// docs/adr/0004-webgl2-first-on-the-web.md gives the reason for the WebGL2 base.
pub(crate) fn required_limits(
    level: RenderLevel,
    adapter_limits: wgpu::Limits,
) -> Result<wgpu::Limits, RenderError> {
    match level {
        RenderLevel::Full => Ok(adapter_limits),
        RenderLevel::Standard => {
            Ok(wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter_limits))
        }
        RenderLevel::Basic => Err(RenderError::BasicNotAvailable),
    }
}

#[cfg(test)]
mod tests {
    use super::required_limits;
    use phi_render::RenderLevel;

    #[test]
    fn the_primary_adapter_request_prefers_the_high_performance_gpu() {
        let options = super::preferred_adapter_options(None);
        assert_eq!(
            options.power_preference,
            wgpu::PowerPreference::HighPerformance
        );
        assert!(!options.force_fallback_adapter);
        assert!(!options.apply_limit_buckets);
    }

    #[test]
    fn the_texture_size_limits_come_from_the_adapter() {
        let adapter = wgpu::Limits {
            max_texture_dimension_1d: 16384,
            max_texture_dimension_2d: 16384,
            max_texture_dimension_3d: 4096,
            ..wgpu::Limits::downlevel_webgl2_defaults()
        };

        let limits = required_limits(RenderLevel::Standard, adapter).unwrap();

        assert_eq!(limits.max_texture_dimension_1d, 16384);
        assert_eq!(limits.max_texture_dimension_2d, 16384);
        assert_eq!(limits.max_texture_dimension_3d, 4096);
    }

    #[test]
    fn full_uses_all_the_adapter_limits() {
        let adapter = wgpu::Limits {
            max_storage_buffers_per_shader_stage: 8,
            max_compute_invocations_per_workgroup: 256,
            ..wgpu::Limits::default()
        };
        assert_eq!(
            required_limits(RenderLevel::Full, adapter.clone()).unwrap(),
            adapter
        );
    }

    #[test]
    fn a_stronger_adapter_still_gets_only_the_webgl2_limits() {
        let adapter = wgpu::Limits {
            max_storage_buffers_per_shader_stage: 8,
            max_compute_invocations_per_workgroup: 256,
            ..wgpu::Limits::default()
        };

        let limits = required_limits(RenderLevel::Standard, adapter).unwrap();

        assert_eq!(limits.max_storage_buffers_per_shader_stage, 0);
        assert_eq!(limits.max_compute_invocations_per_workgroup, 0);
    }

    #[test]
    fn a_webgl2_adapter_with_four_color_attachments_can_give_the_required_limits() {
        // WebGL2 guarantees four. Chromium with SwiftShader gives six.
        let webgl2 = wgpu::Limits {
            max_color_attachments: 4,
            ..wgpu::Limits::downlevel_webgl2_defaults()
        };

        assert!(required_limits(RenderLevel::Standard, webgl2.clone())
            .unwrap()
            .check_limits(&webgl2));
    }

    #[test]
    fn basic_has_no_gpu_limits() {
        assert!(required_limits(RenderLevel::Basic, wgpu::Limits::default()).is_err());
    }

    #[test]
    fn a_webgl2_adapter_can_give_the_required_limits() {
        let webgl2 = wgpu::Limits::downlevel_webgl2_defaults();

        assert!(required_limits(RenderLevel::Standard, webgl2.clone())
            .unwrap()
            .check_limits(&webgl2));
    }
}
