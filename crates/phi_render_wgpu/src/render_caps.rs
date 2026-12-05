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
        if info.backend == wgpu::Backend::BrowserWebGpu && info.device_type == wgpu::DeviceType::Cpu
        {
            return Err(RenderError::NoAdapter);
        }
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

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn the_real_adapter_reports_its_level_and_honors_the_standard_ceiling() {
        let adapter = pollster::block_on(crate::gpu_fallback::try_backends(
            !cfg!(target_os = "macos"),
            |backend| {
                std::future::ready(
                    crate::gpu::headless_adapter(backend.mask()).ok_or(RenderError::NoAdapter),
                )
            },
        ))
        .expect("headless GPU adapter");
        let info = adapter.get_info();
        let available = RenderCaps::from_adapter(adapter, None).expect("adapter capabilities");
        let expected = if info.backend == wgpu::Backend::Gl {
            RenderLevel::Standard
        } else {
            RenderLevel::Full
        };
        assert_eq!(available.level, expected, "{} adapter", info.name);

        let standard = RenderCaps::from_adapter(adapter, Some(RenderLevel::Standard))
            .expect("Standard adapter capabilities");
        assert_eq!(standard.info().level, RenderLevel::Standard);
        assert_eq!(standard.info().adapter, info.name);
        assert_eq!(
            standard.limits,
            wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits()),
        );
    }
}
