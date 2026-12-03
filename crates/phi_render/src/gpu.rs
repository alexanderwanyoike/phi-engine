//! The GPU adapter that all headless renderers in the process share, and the device limits of all renderers.

/// Gives the headless adapter of the process, or `None` if it has no adapter.
///
/// The process chooses it once, and each renderer makes its own device from
/// it. Separate instances on separate threads crash the Vulkan loader
/// 1.4.341 in `vkSetDebugUtilsObjectNameEXT`, and adapter requests on
/// separate threads at the same time fail in the wgpu 23 EGL back end with
/// `BadAccess` (see `tests/parallel_renderers.rs`). If the process finds
/// no adapter, it does not try again.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn headless_adapter() -> Option<&'static wgpu::Adapter> {
    static ADAPTER: std::sync::OnceLock<Option<wgpu::Adapter>> = std::sync::OnceLock::new();
    ADAPTER.get_or_init(choose_headless_adapter).as_ref()
}

/// A browser page has one thread, and `wgpu` types are not `Sync` there.
#[cfg(target_arch = "wasm32")]
pub(crate) fn headless_adapter() -> Option<&'static wgpu::Adapter> {
    thread_local! {
        static ADAPTER: &'static Option<wgpu::Adapter> =
            Box::leak(Box::new(choose_headless_adapter()));
    }
    ADAPTER.with(|adapter| adapter.as_ref())
}

fn choose_headless_adapter() -> Option<wgpu::Adapter> {
    let instance = crate::spike::instance();
    #[cfg(not(target_arch = "wasm32"))]
    crate::spike::log_adapters(&instance);
    if let Some(adapter) = crate::spike::named_adapter(&instance, None) {
        crate::spike::log_chosen(&adapter, "PHI_SPIKE_ADAPTER");
        return Some(adapter);
    }
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: None,
        force_fallback_adapter: false,
    }))
    .or_else(|| {
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: None,
            force_fallback_adapter: true,
        }))
    });
    if let Some(adapter) = adapter.as_ref() {
        crate::spike::log_chosen(adapter, "request_adapter HighPerformance");
    }
    adapter
}

/// The device limits that a renderer asks for on an adapter with these limits.
///
/// docs/adr/0004-webgl2-first-on-the-web.md gives the reason for the WebGL2 base.
pub(crate) fn required_limits(adapter_limits: wgpu::Limits) -> wgpu::Limits {
    wgpu::Limits {
        // The renderer draws to one target in each pass. WebGL2 guarantees four, but the
        // wgpu 23 WebGL2 defaults ask for eight, which some browsers do not have.
        max_color_attachments: 4,
        ..wgpu::Limits::downlevel_webgl2_defaults()
    }
    .using_resolution(adapter_limits)
}

#[cfg(test)]
mod tests {
    use super::required_limits;

    #[test]
    fn the_texture_size_limits_come_from_the_adapter() {
        let adapter = wgpu::Limits {
            max_texture_dimension_1d: 16384,
            max_texture_dimension_2d: 16384,
            max_texture_dimension_3d: 4096,
            ..wgpu::Limits::downlevel_webgl2_defaults()
        };

        let limits = required_limits(adapter);

        assert_eq!(limits.max_texture_dimension_1d, 16384);
        assert_eq!(limits.max_texture_dimension_2d, 16384);
        assert_eq!(limits.max_texture_dimension_3d, 4096);
    }

    #[test]
    fn a_stronger_adapter_still_gets_only_the_webgl2_limits() {
        let adapter = wgpu::Limits {
            max_storage_buffers_per_shader_stage: 8,
            max_compute_invocations_per_workgroup: 256,
            ..wgpu::Limits::default()
        };

        let limits = required_limits(adapter);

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

        assert!(required_limits(webgl2.clone()).check_limits(&webgl2));
    }

    #[test]
    fn a_webgl2_adapter_can_give_the_required_limits() {
        let webgl2 = wgpu::Limits::downlevel_webgl2_defaults();

        assert!(required_limits(webgl2.clone()).check_limits(&webgl2));
    }
}
