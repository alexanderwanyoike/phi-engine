use std::collections::HashMap;

use phi_scene::{Material3D, TextureLink};
use wgpu::util::DeviceExt;

use crate::{
    render_texture_targets::RenderTextureTargets, ImageColorSpace, RenderError, TextureStore,
};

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
        targets: &RenderTextureTargets,
        maps: impl IntoIterator<Item = MaterialMaps>,
    ) -> Result<(), RenderError> {
        let sample = |link| match link {
            Some(TextureLink::Image(handle)) => Ok(textures
                .get(handle, ImageColorSpace::Srgb)
                .map_or((&self.white, &self.sampler), |texture| {
                    (&texture.view, &texture.sampler)
                })),
            Some(TextureLink::Render(id)) => targets.sample(id),
            None => Ok((&self.white, &self.sampler)),
        };
        self.groups.retain(|maps, group| {
            sample(maps.base).is_ok_and(|(view, _)| &group.base == view)
                && sample(maps.emissive).is_ok_and(|(view, _)| &group.emissive == view)
        });
        for maps in maps {
            let std::collections::hash_map::Entry::Vacant(entry) = self.groups.entry(maps) else {
                continue;
            };
            let (base, base_sampler) = sample(maps.base)?;
            let (emissive, emissive_sampler) = sample(maps.emissive)?;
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
                        resource: wgpu::BindingResource::Sampler(base_sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::TextureView(emissive),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: wgpu::BindingResource::Sampler(emissive_sampler),
                    },
                ],
            });
            entry.insert(MaterialGroup {
                group,
                base: base.clone(),
                emissive: emissive.clone(),
            });
        }
        Ok(())
    }

    pub(crate) fn bind(&self, pass: &mut wgpu::RenderPass<'_>, maps: MaterialMaps) {
        pass.set_bind_group(3, &self.groups[&maps].group, &[]);
    }
}
