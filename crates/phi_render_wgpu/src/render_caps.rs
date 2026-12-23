use phi_render::{choose_level, FrameStats, Platform, Probe, RenderInfo, RenderLevel};

use crate::joint_buffer::BLOCK_BYTES;
use crate::pass_3d::DEPTH_FORMAT;
use crate::pipeline_hdr::SceneTargetConfig;

use crate::RenderError;

/// The GPU capabilities for the selected rendering level.
#[derive(Debug, Clone)]
pub struct RenderCaps {
    pub level: RenderLevel,
    pub limits: wgpu::Limits,
    pub available_features: wgpu::Features,
    pub adapter: String,
    pub msaa4_available: bool,
}

impl RenderCaps {
    pub fn info(&self) -> RenderInfo {
        RenderInfo {
            level: self.level,
            adapter: self.adapter.clone(),
        }
    }

    pub(crate) fn with_output_format(
        mut self,
        adapter: &wgpu::Adapter,
        output_format: wgpu::TextureFormat,
    ) -> Self {
        let scene_format = SceneTargetConfig::new(self.level, output_format).format;
        self.msaa4_available = self.level != RenderLevel::Basic
            && supports_msaa4(
                adapter.get_texture_format_features(scene_format),
                adapter.get_texture_format_features(DEPTH_FORMAT),
            );
        self
    }

    pub(crate) fn frame_stats(&self) -> FrameStats {
        let mut stats = FrameStats::new(self.info());
        stats.msaa4_available = self.msaa4_available;
        stats.ambient_occlusion_available =
            crate::ambient_occlusion::available(self.level, &self.limits);
        stats.max_texture_size = Some(self.limits.max_texture_dimension_2d);
        stats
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
        ) && standard
            && supports_full_skinning(&limits, adapter.get_downlevel_capabilities().flags);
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
            msaa4_available: false,
        })
    }
}

fn supports_full_skinning(limits: &wgpu::Limits, flags: wgpu::DownlevelFlags) -> bool {
    flags.contains(wgpu::DownlevelFlags::VERTEX_STORAGE)
        && limits.max_dynamic_storage_buffers_per_pipeline_layout > 0
        && limits.max_storage_buffers_per_shader_stage > 0
        && limits.max_storage_buffer_binding_size >= BLOCK_BYTES
}

pub(crate) fn supports_msaa4(
    color: wgpu::TextureFormatFeatures,
    depth: wgpu::TextureFormatFeatures,
) -> bool {
    use wgpu::{TextureFormatFeatureFlags as Flags, TextureUsages};
    [color, depth].iter().all(|format| {
        format
            .allowed_usages
            .contains(TextureUsages::RENDER_ATTACHMENT)
            && format.flags.sample_count_supported(4)
    }) && color.flags.contains(Flags::MULTISAMPLE_RESOLVE)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn the_stats_give_the_texture_limit_of_the_device() {
        let caps = RenderCaps {
            level: RenderLevel::Standard,
            limits: wgpu::Limits {
                max_texture_dimension_2d: 4096,
                ..wgpu::Limits::downlevel_webgl2_defaults()
            },
            available_features: wgpu::Features::empty(),
            adapter: "test adapter".to_owned(),
            msaa4_available: false,
        };

        assert_eq!(caps.frame_stats().max_texture_size, Some(4096));
    }

    #[test]
    fn full_needs_a_dynamic_storage_joint_binding_in_the_vertex_stage() {
        let limits = wgpu::Limits::default();
        let flags = wgpu::DownlevelFlags::VERTEX_STORAGE;
        assert!(supports_full_skinning(&limits, flags));
        assert!(!supports_full_skinning(
            &limits,
            wgpu::DownlevelFlags::empty()
        ));
        for unsupported in [
            wgpu::Limits {
                max_dynamic_storage_buffers_per_pipeline_layout: 0,
                ..limits.clone()
            },
            wgpu::Limits {
                max_storage_buffers_per_shader_stage: 0,
                ..limits.clone()
            },
            wgpu::Limits {
                max_storage_buffer_binding_size: 4096,
                ..limits.clone()
            },
        ] {
            assert!(!supports_full_skinning(&unsupported, flags));
        }
    }

    #[test]
    fn four_samples_need_color_resolve_and_four_sample_depth() {
        use wgpu::{TextureFormatFeatureFlags as Flags, TextureFormatFeatures, TextureUsages};

        let features = |flags| TextureFormatFeatures {
            allowed_usages: TextureUsages::RENDER_ATTACHMENT,
            flags,
        };
        let color = features(Flags::MULTISAMPLE_X4 | Flags::MULTISAMPLE_RESOLVE);
        let depth = features(Flags::MULTISAMPLE_X4);
        assert!(supports_msaa4(color, depth));
        assert!(!supports_msaa4(features(Flags::MULTISAMPLE_X4), depth));
        assert!(!supports_msaa4(color, features(Flags::empty())));
        assert!(!supports_msaa4(features(Flags::MULTISAMPLE_RESOLVE), depth));
    }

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
        let expected = if info.backend == wgpu::Backend::Gl
            || !supports_full_skinning(
                &adapter.limits(),
                adapter.get_downlevel_capabilities().flags,
            ) {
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
