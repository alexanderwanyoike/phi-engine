use std::collections::BTreeMap;
use std::sync::Arc;

use phi_asset::Handle;
use phi_scene::{Image, ImageFilter};

use crate::sprite_batch::{SpriteKind, SpriteRun};
use crate::{ImageColorSpace, ImageTexture, TextureStore};

type BindingKey = (Handle<Image>, ImageFilter);

struct SpriteBinding {
    group: wgpu::BindGroup,
    image: Arc<Image>,
    version: u32,
}

impl SpriteBinding {
    fn matches(&self, texture: &ImageTexture) -> bool {
        self.version == texture.version && Arc::ptr_eq(&self.image, &texture.image)
    }
}

pub(crate) struct SpriteBindings {
    pub(crate) layout: wgpu::BindGroupLayout,
    nearest: wgpu::Sampler,
    smooth: wgpu::Sampler,
    groups: BTreeMap<BindingKey, SpriteBinding>,
}

impl SpriteBindings {
    pub(crate) fn new(device: &wgpu::Device) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("phi_sprite_image_layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let nearest = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("phi_pixelated_sprite"),
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            lod_max_clamp: 0.0,
            ..Default::default()
        });
        let smooth = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("phi_smooth_sprite"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        Self {
            layout,
            nearest,
            smooth,
            groups: BTreeMap::new(),
        }
    }

    pub(crate) fn prepare(
        &mut self,
        device: &wgpu::Device,
        textures: &TextureStore,
        runs: &[SpriteRun],
    ) {
        self.groups.retain(|(handle, _), binding| {
            textures
                .get(*handle, ImageColorSpace::Srgb)
                .is_some_and(|texture| binding.matches(texture))
        });
        for run in runs {
            let SpriteKind::Image(handle, filter) = run.kind else {
                continue;
            };
            let Some(texture) = textures.get(handle, ImageColorSpace::Srgb) else {
                continue;
            };
            let key = (handle, filter);
            if self.groups.contains_key(&key) {
                continue;
            }
            let sampler = match filter {
                ImageFilter::Smooth => &self.smooth,
                ImageFilter::Pixelated => &self.nearest,
            };
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("phi_sprite_image"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&texture.view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(sampler),
                    },
                ],
            });
            self.groups.insert(
                key,
                SpriteBinding {
                    group,
                    image: texture.image.clone(),
                    version: texture.version,
                },
            );
        }
    }

    pub(crate) fn get(
        &self,
        handle: Handle<Image>,
        filter: ImageFilter,
    ) -> Option<&wgpu::BindGroup> {
        self.groups
            .get(&(handle, filter))
            .map(|binding| &binding.group)
    }
}
