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
}

impl From<Material3D> for MaterialMaps {
    fn from(material: Material3D) -> Self {
        Self {
            base: material.base_color_texture,
            emissive: material.emissive_texture,
        }
    }
}

impl MaterialMaps {
    pub(crate) fn layout_entries() -> [wgpu::BindGroupLayoutEntry; 4] {
        [0, 1, 2, 3].map(|binding| wgpu::BindGroupLayoutEntry {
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
        })
    }
}

pub(crate) type TextureSample<'a> = (&'a wgpu::TextureView, &'a wgpu::Sampler);

pub(crate) fn sample_texture<'a>(
    link: Option<TextureLink>,
    textures: &'a TextureStore,
    targets: &'a RenderTextureTargets,
    fallback: TextureSample<'a>,
) -> Result<TextureSample<'a>, RenderError> {
    match link {
        Some(TextureLink::Image(handle)) => Ok(textures
            .get(handle, ImageColorSpace::Srgb)
            .map_or(fallback, |texture| (&texture.view, &texture.sampler))),
        Some(TextureLink::Render(id)) => targets.sample(id),
        None => Ok(fallback),
    }
}

pub(crate) fn map_entries<'a>(
    (base, base_sampler): TextureSample<'a>,
    (emissive, emissive_sampler): TextureSample<'a>,
) -> [wgpu::BindGroupEntry<'a>; 4] {
    [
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
    ]
}

#[cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]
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

    #[cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]
    pub(crate) fn primary(self) -> Self {
        Self { pass: 0, ..self }
    }

    #[cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]
    pub(crate) fn extra(self, index: usize) -> Self {
        Self {
            pass: index + 1,
            ..self
        }
    }

    #[cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]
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
        let sample = |link| sample_texture(link, textures, targets, (&self.white, &self.sampler));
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
                entries: &map_entries((base, base_sampler), (emissive, emissive_sampler)),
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

    #[cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]
    pub(crate) fn fallback(&self) -> TextureSample<'_> {
        (&self.white, &self.sampler)
    }
}
