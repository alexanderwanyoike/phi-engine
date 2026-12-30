use std::collections::{HashMap, HashSet};

use phi_render::{RenderLevel, RenderTextureDesc};
use phi_scene::RenderTextureId;

use crate::{pass_3d::DEPTH_FORMAT, RenderError};

pub(crate) fn format(level: RenderLevel) -> wgpu::TextureFormat {
    if level == RenderLevel::Full {
        wgpu::TextureFormat::Rgba16Float
    } else {
        wgpu::TextureFormat::Rgba8UnormSrgb
    }
}

pub(crate) struct RenderTextureTarget {
    pub(crate) texture: wgpu::Texture,
    pub(crate) view: wgpu::TextureView,
    pub(crate) depth: wgpu::TextureView,
}

impl RenderTextureTarget {
    fn new(device: &wgpu::Device, size: (u32, u32), format: wgpu::TextureFormat) -> Self {
        let make_texture = |format, usage| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some("phi_render_texture"),
                size: wgpu::Extent3d {
                    width: size.0,
                    height: size.1,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
            })
        };
        let texture = make_texture(
            format,
            wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
        );
        let view = texture.create_view(&Default::default());
        let depth = make_texture(DEPTH_FORMAT, wgpu::TextureUsages::RENDER_ATTACHMENT)
            .create_view(&Default::default());
        Self {
            texture,
            view,
            depth,
        }
    }

    pub(crate) fn size(&self) -> (u32, u32) {
        (self.texture.width(), self.texture.height())
    }

    pub(crate) fn begin<'a>(
        &self,
        encoder: &'a mut wgpu::CommandEncoder,
        clear: wgpu::Color,
        depth: bool,
    ) -> wgpu::RenderPass<'a> {
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("phi_texture_camera_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(clear),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: depth.then_some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        })
    }
}

pub(crate) struct RenderTextureTargets {
    targets: HashMap<RenderTextureId, RenderTextureTarget>,
    /// The scaled textures that are smaller than their scale asks, so that each warns once.
    limited: HashSet<RenderTextureId>,
    sampler: wgpu::Sampler,
}

impl RenderTextureTargets {
    pub(crate) fn new(device: &wgpu::Device) -> Self {
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("phi_render_texture_sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        Self {
            targets: HashMap::new(),
            limited: HashSet::new(),
            sampler,
        }
    }

    pub(crate) fn sample(
        &self,
        id: RenderTextureId,
    ) -> Result<(&wgpu::TextureView, &wgpu::Sampler), RenderError> {
        Ok((&self.get(id)?.view, &self.sampler))
    }

    pub(crate) fn prepare(
        &mut self,
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        descriptions: &[RenderTextureDesc],
        output_size: (u32, u32),
        level: RenderLevel,
    ) -> Result<(), RenderError> {
        let max = device.limits().max_texture_dimension_2d;
        for desc in descriptions {
            let (width, height) = desc.size_within(output_size, max);
            if width == 0 || height == 0 || width > max || height > max {
                return Err(RenderError::RenderTextureSize {
                    name: desc.name.clone(),
                    width,
                    height,
                    max,
                });
            }
        }
        self.targets
            .retain(|id, _| descriptions.iter().any(|desc| desc.id == *id));
        self.limited
            .retain(|id| descriptions.iter().any(|desc| desc.id == *id));
        for desc in descriptions {
            let size = desc.size_within(output_size, max);
            self.warn_if_limited(desc, desc.pixel_size(output_size), size, max);
            if self
                .targets
                .get(&desc.id)
                .is_some_and(|target| target.size() == size)
            {
                continue;
            }
            let target = RenderTextureTarget::new(device, size, format(level));
            // A declared texture is sampleable before the first camera is active.
            drop(target.begin(encoder, wgpu::Color::BLACK, true));
            self.targets.insert(desc.id, target);
        }
        Ok(())
    }

    fn warn_if_limited(
        &mut self,
        desc: &RenderTextureDesc,
        wanted: (u32, u32),
        used: (u32, u32),
        max: u32,
    ) {
        if wanted == used {
            self.limited.remove(&desc.id);
        } else if self.limited.insert(desc.id) {
            tracing::warn!(
                "Render texture {:?} needs {} by {}, but this GPU permits at most {max} pixels on \
                 each axis. It draws at {} by {}",
                desc.name,
                wanted.0,
                wanted.1,
                used.0,
                used.1,
            );
        }
    }

    pub(crate) fn get(&self, id: RenderTextureId) -> Result<&RenderTextureTarget, RenderError> {
        self.targets
            .get(&id)
            .ok_or(RenderError::UnknownRenderTexture(id.index()))
    }
}
