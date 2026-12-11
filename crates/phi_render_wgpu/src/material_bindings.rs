use std::collections::HashMap;

use phi_scene::{Material3D, TextureLink};
use wgpu::util::DeviceExt;

use crate::{ImageColorSpace, ImageTexture, TextureStore};

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub(crate) struct MaterialMaps {
    pub(crate) base: Option<TextureLink>,
    pub(crate) emissive: Option<TextureLink>,
}

impl From<Material3D> for MaterialMaps {
    fn from(material: Material3D) -> Self {
        Self {
            base: material.base_color_texture,
            emissive: material.emissive_texture,
        }
    }
}

struct MaterialGroup {
    group: wgpu::BindGroup,
    base: wgpu::TextureView,
    emissive: wgpu::TextureView,
}

pub(crate) struct MaterialBindings {
    pub(crate) layout: wgpu::BindGroupLayout,
    white: wgpu::TextureView,
    sampler: wgpu::Sampler,
    groups: HashMap<MaterialMaps, MaterialGroup>,
}

impl MaterialBindings {
    pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let entries = [0, 1, 2, 3].map(|binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: if binding % 2 == 0 {
                wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                }
            } else {
                wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)
            },
            count: None,
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("phi_material_layout"),
            entries: &entries,
        });
        let white = device
            .create_texture_with_data(
                queue,
                &wgpu::TextureDescriptor {
                    label: Some("phi_white_material_map"),
                    size: wgpu::Extent3d {
                        width: 1,
                        height: 1,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::Rgba8UnormSrgb,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                },
                wgpu::util::TextureDataOrder::LayerMajor,
                &[255; 4],
            )
            .create_view(&Default::default());
        let sampler = device.create_sampler(&Default::default());
        Self {
            layout,
            white,
            sampler,
            groups: HashMap::new(),
        }
    }

    pub(crate) fn prepare(
        &mut self,
        device: &wgpu::Device,
        textures: &TextureStore,
        maps: impl IntoIterator<Item = MaterialMaps>,
    ) {
        let view = |link| texture(textures, link).map_or(&self.white, |texture| &texture.view);
        self.groups.retain(|maps, group| {
            &group.base == view(maps.base) && &group.emissive == view(maps.emissive)
        });
        for maps in maps {
            self.groups.entry(maps).or_insert_with(|| {
                let base = view(maps.base);
                let emissive = view(maps.emissive);
                let sampler = |link| {
                    texture(textures, link).map_or(&self.sampler, |texture| &texture.sampler)
                };
                let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("phi_material_group"),
                    layout: &self.layout,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: wgpu::BindingResource::TextureView(base),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::Sampler(sampler(maps.base)),
                        },
                        wgpu::BindGroupEntry {
                            binding: 2,
                            resource: wgpu::BindingResource::TextureView(emissive),
                        },
                        wgpu::BindGroupEntry {
                            binding: 3,
                            resource: wgpu::BindingResource::Sampler(sampler(maps.emissive)),
                        },
                    ],
                });
                MaterialGroup {
                    group,
                    base: base.clone(),
                    emissive: emissive.clone(),
                }
            });
        }
    }

    pub(crate) fn bind(&self, pass: &mut wgpu::RenderPass<'_>, maps: MaterialMaps) {
        pass.set_bind_group(3, &self.groups[&maps].group, &[]);
    }
}

fn texture(store: &TextureStore, link: Option<TextureLink>) -> Option<&ImageTexture> {
    let TextureLink::Image(handle) = link? else {
        return None;
    };
    store.get(handle, ImageColorSpace::Srgb)
}
