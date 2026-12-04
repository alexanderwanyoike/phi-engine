use phi_render::{choose_level, Platform, Probe, RenderInfo, RenderLevel};

use crate::RenderError;

/// The GPU capabilities for the selected rendering level.
#[derive(Debug, Clone)]
pub struct RenderCaps {
    pub level: RenderLevel,
    pub limits: wgpu::Limits,
    pub available_features: wgpu::Features,
    pub adapter: String,
}

impl RenderCaps {
    pub fn info(&self) -> RenderInfo {
        RenderInfo {
            level: self.level,
            adapter: self.adapter.clone(),
        }
    }

    pub(crate) fn from_adapter(
        adapter: &wgpu::Adapter,
        forced: Option<RenderLevel>,
    ) -> Result<Self, RenderError> {
        let info = adapter.get_info();
        let limits = adapter.limits();
        let standard = crate::gpu::required_limits(RenderLevel::Standard, limits.clone())?
            .check_limits(&limits);
        let full = matches!(
            info.backend,
            wgpu::Backend::Vulkan
                | wgpu::Backend::Dx12
                | wgpu::Backend::Metal
                | wgpu::Backend::BrowserWebGpu
        ) && standard;
        let level = choose_level(&Probe {
            platform: if cfg!(target_arch = "wasm32") {
                Platform::Browser
            } else {
                Platform::Desktop
            },
            full,
            standard,
            full_opt_in: false,
            forced,
        });
        Ok(Self {
            level,
            limits: crate::gpu::required_limits(level, limits)?,
            available_features: adapter.features(),
            adapter: info.name,
        })
    }
}
