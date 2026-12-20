use std::collections::HashMap;

use phi_asset::Handle;
use phi_core::Entity;
use phi_render::{FrameDesc, MeshInstanceDesc};
use phi_scene::{GameMaterial, Material3D, TextureLink};
use wgpu::util::DeviceExt;

use crate::{
    render_texture_targets::RenderTextureTargets, ImageColorSpace, RenderError, TextureStore,
};

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub(crate) struct MaterialMaps {
    pub(crate) base: Option<TextureLink>,
    pub(crate) emissive: Option<TextureLink>,
    pub(crate) metallic_roughness: Option<TextureLink>,
    pub(crate) occlusion: Option<TextureLink>,
    pub(crate) normal: Option<TextureLink>,
}

impl From<Material3D> for MaterialMaps {
    fn from(material: Material3D) -> Self {
        Self {
            base: material.base_color_texture,
            emissive: material.emissive_texture,
            metallic_roughness: material.metallic_roughness_texture,
            occlusion: material.occlusion_texture,
            normal: material.normal_texture,
        }
    }
}

/// The number of maps in group 3. Each map has a texture binding and then a sampler binding.
pub(crate) const MAP_COUNT: usize = 5;

impl MaterialMaps {
    /// Each map in binding order, with the colour space of its image.
    pub(crate) fn links(self) -> [(Option<TextureLink>, ImageColorSpace); MAP_COUNT] {
        [
            (self.base, ImageColorSpace::Srgb),
            (self.emissive, ImageColorSpace::Srgb),
            (self.metallic_roughness, ImageColorSpace::Linear),
            (self.occlusion, ImageColorSpace::Linear),
            (self.normal, ImageColorSpace::Linear),
        ]
    }

    pub(crate) fn layout_entries() -> [wgpu::BindGroupLayoutEntry; 2 * MAP_COUNT] {
        std::array::from_fn(|binding| wgpu::BindGroupLayoutEntry {
            binding: binding as u32,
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
        })
    }
}

pub(crate) type TextureSample<'a> = (&'a wgpu::TextureView, &'a wgpu::Sampler);

pub(crate) fn sample_texture<'a>(
    link: Option<TextureLink>,
    color: ImageColorSpace,
    textures: &'a TextureStore,
    targets: &'a RenderTextureTargets,
    fallback: TextureSample<'a>,
) -> Result<TextureSample<'a>, RenderError> {
    match link {
        Some(TextureLink::Image(handle)) => Ok(textures
            .get(handle, color)
            .map_or(fallback, |texture| (&texture.view, &texture.sampler))),
        Some(TextureLink::Render(id)) => targets.sample(id),
        None => Ok(fallback),
    }
}

/// The view and sampler of each map, or the fallback for a missing or loading map.
pub(crate) fn sample_maps<'a>(
    maps: MaterialMaps,
    textures: &'a TextureStore,
    targets: &'a RenderTextureTargets,
    fallback: TextureSample<'a>,
) -> Result<[TextureSample<'a>; MAP_COUNT], RenderError> {
    let mut samples = [fallback; MAP_COUNT];
    for (sample, (link, color)) in samples.iter_mut().zip(maps.links()) {
        *sample = sample_texture(link, color, textures, targets, fallback)?;
    }
    Ok(samples)
}

pub(crate) fn map_entries(
    maps: [TextureSample<'_>; MAP_COUNT],
) -> [wgpu::BindGroupEntry<'_>; 2 * MAP_COUNT] {
    std::array::from_fn(|binding| {
        let (view, sampler) = maps[binding / 2];
        wgpu::BindGroupEntry {
            binding: binding as u32,
            resource: if binding % 2 == 0 {
                wgpu::BindingResource::TextureView(view)
            } else {
                wgpu::BindingResource::Sampler(sampler)
            },
        }
    })
}

#[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
pub(crate) fn game_sampler(device: &wgpu::Device) -> wgpu::Sampler {
    device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("phi_game_material_sampler"),
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::Repeat,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        ..Default::default()
    })
}

pub(crate) fn solid_map(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    label: &str,
    pixel: [u8; 4],
) -> wgpu::TextureView {
    device
        .create_texture_with_data(
            queue,
            &wgpu::TextureDescriptor {
                label: Some(label),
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
            &pixel,
        )
        .create_view(&Default::default())
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct GameMaterialKey {
    pub(crate) file: Handle<GameMaterial>,
    pub(crate) instance: Option<Entity>,
    pub(crate) skinned: bool,
    pub(crate) mirrored: bool,
    pass: usize,
}

impl GameMaterialKey {
    pub(crate) fn is_primary(self) -> bool {
        self.pass == 0
    }

    #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
    pub(crate) fn primary(self) -> Self {
        Self { pass: 0, ..self }
    }

    #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
    pub(crate) fn extra(self, index: usize) -> Self {
        Self {
            pass: index + 1,
            ..self
        }
    }

    #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
    pub(crate) fn pipeline_index(self) -> usize {
        self.pass
    }

    pub(crate) fn for_mesh(frame: &FrameDesc, mesh: &MeshInstanceDesc) -> Option<Self> {
        Some(Self {
            file: mesh.material.file?,
            instance: mesh
                .entity
                .filter(|entity| frame.material_params.contains_key(entity)),
            skinned: mesh.skin.is_some(),
            mirrored: mesh.mirrored(),
            pass: 0,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct DrawMaterial {
    pub(crate) maps: MaterialMaps,
    pub(crate) game: Option<GameMaterialKey>,
}

impl DrawMaterial {
    pub(crate) fn for_mesh(frame: &FrameDesc, mesh: &MeshInstanceDesc, visible: bool) -> Self {
        Self {
            maps: if visible {
                mesh.material.into()
            } else {
                MaterialMaps::default()
            },
            game: GameMaterialKey::for_mesh(frame, mesh),
        }
    }

    pub(crate) fn for_shadow(self) -> Self {
        Self {
            maps: MaterialMaps::default(),
            ..self
        }
    }
}

struct MaterialGroup {
    group: wgpu::BindGroup,
    views: [wgpu::TextureView; MAP_COUNT],
}

pub(crate) struct MaterialBindings {
    pub(crate) layout: wgpu::BindGroupLayout,
    white: wgpu::TextureView,
    sampler: wgpu::Sampler,
    groups: HashMap<MaterialMaps, MaterialGroup>,
}

impl MaterialBindings {
    pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("phi_material_layout"),
            entries: &MaterialMaps::layout_entries(),
        });
        let white = solid_map(device, queue, "phi_white_material_map", [255; 4]);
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
        let sample = |maps| sample_maps(maps, textures, targets, (&self.white, &self.sampler));
        self.groups.retain(|maps, group| {
            sample(*maps).is_ok_and(|samples| {
                samples
                    .iter()
                    .zip(&group.views)
                    .all(|((view, _), cached)| *view == cached)
            })
        });
        for maps in maps {
            let std::collections::hash_map::Entry::Vacant(entry) = self.groups.entry(maps) else {
                continue;
            };
            let samples = sample(maps)?;
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("phi_material_group"),
                layout: &self.layout,
                entries: &map_entries(samples),
            });
            entry.insert(MaterialGroup {
                group,
                views: samples.map(|(view, _)| view.clone()),
            });
        }
        Ok(())
    }

    pub(crate) fn bind(&self, pass: &mut wgpu::RenderPass<'_>, maps: MaterialMaps) {
        pass.set_bind_group(3, &self.groups[&maps].group, &[]);
    }

    #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
    pub(crate) fn fallback(&self) -> TextureSample<'_> {
        (&self.white, &self.sampler)
    }
}
