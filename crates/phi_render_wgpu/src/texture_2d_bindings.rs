use std::collections::BTreeMap;

use phi_render::FrameDesc;
use phi_scene::{ImageFilter, TextureLink};

use crate::frame_textures::FrameTextures;
use crate::render_texture_targets::RenderTextureTargets;
use crate::{ImageColorSpace, RenderError, TextureStore};

type BindingKey = (TextureLink, ImageFilter);

struct TextureBinding {
    group: wgpu::BindGroup,
    view: wgpu::TextureView,
}

fn texture_view<'a>(
    textures: &'a TextureStore,
    targets: &'a RenderTextureTargets,
    link: TextureLink,
) -> Result<Option<&'a wgpu::TextureView>, RenderError> {
    match link {
        TextureLink::Image(handle) => Ok(textures
            .get(handle, ImageColorSpace::Srgb)
            .map(|texture| &texture.view)),
        TextureLink::Render(id) => Ok(Some(&targets.get(id)?.view)),
    }
}

pub(crate) struct Texture2DBindings {
    pub(crate) layout: wgpu::BindGroupLayout,
    nearest: wgpu::Sampler,
    smooth: wgpu::Sampler,
    groups: BTreeMap<BindingKey, TextureBinding>,
}

impl Texture2DBindings {
    pub(crate) fn new(device: &wgpu::Device) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("phi_texture_2d_layout"),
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

    pub(crate) fn prepare<I: Iterator<Item = BindingKey>>(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        frame_textures: &mut FrameTextures<'_>,
        keys: impl Fn() -> I,
    ) -> Result<(), RenderError> {
        let textures = &mut *frame_textures.images;
        let targets = frame_textures.targets;
        for (link, _) in keys() {
            if let TextureLink::Image(handle) = link {
                textures.upload(
                    device,
                    queue,
                    &frame.assets.images,
                    handle,
                    ImageColorSpace::Srgb,
                )?;
            }
        }
        // Uploads can change the views of image files.
        self.groups.retain(|(link, _), binding| {
            matches!(texture_view(textures, targets, *link), Ok(Some(view)) if *view == binding.view)
        });
        for (link, filter) in keys() {
            let Some(view) = texture_view(textures, targets, link)? else {
                continue;
            };
            let key = (link, filter);
            if self.groups.contains_key(&key) {
                continue;
            }
            let sampler = match filter {
                ImageFilter::Smooth => &self.smooth,
                ImageFilter::Pixelated => &self.nearest,
            };
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("phi_texture_2d"),
                layout: &self.layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(sampler),
                    },
                ],
            });
            self.groups.insert(
                key,
                TextureBinding {
                    group,
                    view: view.clone(),
                },
            );
        }
        Ok(())
    }

    pub(crate) fn get(&self, link: TextureLink, filter: ImageFilter) -> Option<&wgpu::BindGroup> {
        self.groups
            .get(&(link, filter))
            .map(|binding| &binding.group)
    }
}
