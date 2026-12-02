//! The GPU that all headless renderers in the process share.

/// The `wgpu` instance and adapter for headless rendering.
///
/// The process chooses them once, and each renderer makes its own device
/// from the adapter. Separate instances on separate threads crash the
/// Vulkan loader 1.4.341 in `vkSetDebugUtilsObjectNameEXT`, and adapter
/// requests on separate threads at the same time fail in the wgpu 23 EGL
/// back end with `BadAccess` (see `tests/parallel_renderers.rs`).
pub(crate) struct HeadlessGpu {
    _instance: wgpu::Instance,
    pub(crate) adapter: wgpu::Adapter,
}

/// Gives the headless GPU of the process, or `None` if it has no adapter.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn headless_gpu() -> Option<&'static HeadlessGpu> {
    static GPU: std::sync::OnceLock<Option<HeadlessGpu>> = std::sync::OnceLock::new();
    GPU.get_or_init(choose_headless_gpu).as_ref()
}

/// A browser page has one thread, and `wgpu` types are not `Sync` there.
#[cfg(target_arch = "wasm32")]
pub(crate) fn headless_gpu() -> Option<&'static HeadlessGpu> {
    thread_local! {
        static GPU: &'static Option<HeadlessGpu> = Box::leak(Box::new(choose_headless_gpu()));
    }
    GPU.with(|gpu| gpu.as_ref())
}

fn choose_headless_gpu() -> Option<HeadlessGpu> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::default());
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
    })?;
    Some(HeadlessGpu {
        _instance: instance,
        adapter,
    })
}
