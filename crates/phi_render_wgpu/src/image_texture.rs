use std::sync::Arc;

use phi_scene::{Image, ImageSampling, ImageWrap};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ImageColorSpace {
    Srgb,
    Linear,
}

impl ImageColorSpace {
    fn format(self) -> wgpu::TextureFormat {
        match self {
            Self::Srgb => wgpu::TextureFormat::Rgba8UnormSrgb,
            Self::Linear => wgpu::TextureFormat::Rgba8Unorm,
        }
    }
}

/// One GPU copy of an image version, for a specific use of its color values.
pub struct ImageTexture {
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub sampler: wgpu::Sampler,
    pub(crate) version: u32,
    pub(crate) image: Arc<Image>,
}

impl ImageTexture {
    pub(crate) fn upload(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        image: Arc<Image>,
        version: u32,
        color: ImageColorSpace,
        first_mip: u32,
    ) -> image::ImageResult<Self> {
        let pixels = image.mips()?;
        let mut width = (image.width() >> first_mip).max(1);
        let mut height = (image.height() >> first_mip).max(1);
        let levels = &pixels[first_mip as usize..];
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("phi_image"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: levels.len() as u32,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: color.format(),
            usage: wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_DST
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        for (level, bytes) in levels.iter().enumerate() {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: level as u32,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                bytes,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(width * 4),
                    rows_per_image: Some(height),
                },
                wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
            );
            width = (width / 2).max(1);
            height = (height / 2).max(1);
        }
        let sampler = image.sampler;
        let mut descriptor = wgpu::SamplerDescriptor {
            label: Some("phi_image_sampler"),
            address_mode_u: address_mode(sampler.wrap_u),
            address_mode_v: address_mode(sampler.wrap_v),
            min_filter: filter(sampler.min_filter),
            mag_filter: filter(sampler.mag_filter),
            mipmap_filter: match sampler.mip_filter {
                ImageSampling::Nearest => wgpu::MipmapFilterMode::Nearest,
                ImageSampling::Linear => wgpu::MipmapFilterMode::Linear,
            },
            ..Default::default()
        };
        if !sampler.mipmaps {
            descriptor.lod_max_clamp = 0.0;
        }
        let sampler = device.create_sampler(&descriptor);
        let view = texture.create_view(&Default::default());
        image.release_cpu_pixels();
        Ok(Self {
            texture,
            view,
            sampler,
            version,
            image,
        })
    }
}

fn address_mode(wrap: ImageWrap) -> wgpu::AddressMode {
    match wrap {
        ImageWrap::Clamp => wgpu::AddressMode::ClampToEdge,
        ImageWrap::Repeat => wgpu::AddressMode::Repeat,
        ImageWrap::Mirror => wgpu::AddressMode::MirrorRepeat,
    }
}

fn filter(sampling: ImageSampling) -> wgpu::FilterMode {
    match sampling {
        ImageSampling::Nearest => wgpu::FilterMode::Nearest,
        ImageSampling::Linear => wgpu::FilterMode::Linear,
    }
}
