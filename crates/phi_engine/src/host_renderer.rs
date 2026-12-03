//! SPIKE: the renderer of the window host. The `basic` feature swaps in the CPU renderer.

#[cfg(feature = "basic")]
pub(crate) type HostRenderer = crate::cpu_window::CpuWindowRenderer;
#[cfg(not(feature = "basic"))]
pub(crate) type HostRenderer = phi_render::WindowedRenderer;
