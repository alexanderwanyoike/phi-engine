use std::collections::{HashMap, HashSet};

use phi_render::{MaterialParamSlot, MaterialShaderLayout};
use phi_scene::TextureLink;

use crate::frame_textures::FrameTextures;
use crate::material_bindings::{
    map_entries, sample_texture, solid_map, DrawMaterial, MaterialBindings, TextureSample,
};
use crate::RenderError;

use super::{
    game_material_pipelines::{GameMaterialPipelines, MaterialBindingData},
    vertex_texture_copies::VertexTextureCopies,
    DepthPass,
};

type ParameterViews<T> = [Option<T>; MaterialShaderLayout::TEXTURE_COUNT];

struct GameMaterialGroup {
    group: wgpu::BindGroup,
    layout: wgpu::BindGroupLayout,
    uniform: Option<wgpu::Buffer>,
    maps: [(wgpu::TextureView, wgpu::Sampler); 2],
    textures: ParameterViews<wgpu::TextureView>,
}

impl GameMaterialGroup {
    fn matches(
        &self,
        data: &MaterialBindingData<'_>,
        maps: [TextureSample<'_>; 2],
        views: &ParameterViews<wgpu::TextureView>,
    ) -> bool {
        &self.layout == data.layout
            && self.uniform == data.params.uniform
            && self
                .maps
                .iter()
                .zip(maps)
                .all(|((cached_view, cached_sampler), (view, sampler))| {
                    cached_view == view && cached_sampler == sampler
                })
            && &self.textures == views
    }
}

pub(super) struct GameMaterialGroups {
    groups: HashMap<(DrawMaterial, Option<DepthPass>), GameMaterialGroup>,
    vertex_inputs: VertexTextureCopies,
    black: wgpu::TextureView,
    sampler: wgpu::Sampler,
}

impl GameMaterialGroups {
    pub(super) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let black = solid_map(device, queue, "phi_zero_material_parameter", [0; 4]);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("phi_game_material_sampler"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });
        Self {
            groups: HashMap::new(),
            vertex_inputs: VertexTextureCopies::default(),
            black,
            sampler,
        }
    }

    pub(super) fn prepare(
        &mut self,
        device: &wgpu::Device,
        textures: &mut FrameTextures<'_>,
        base: &MaterialBindings,
        game: &GameMaterialPipelines,
        materials: impl Iterator<Item = (DrawMaterial, Option<DepthPass>)>,
    ) -> Result<(), RenderError> {
        let mut used = HashSet::new();
        self.vertex_inputs.begin_frame();
        for (material, pass) in materials {
            let Some(data) = material.game.and_then(|key| game.binding_data(key, pass)) else {
                continue;
            };
            let key = (material, pass);
            if !used.insert(key) {
                continue;
            }
            let base_map = sample_texture(
                material.maps.base,
                textures.images,
                textures.targets,
                base.fallback(),
            )?;
            let emissive_map = sample_texture(
                material.maps.emissive,
                textures.images,
                textures.targets,
                base.fallback(),
            )?;
            let mut views = [const { None }; MaterialShaderLayout::TEXTURE_COUNT];
            for slot in data.schema.params.values() {
                if let MaterialParamSlot::Texture { binding } = *slot {
                    let index = (binding - MaterialShaderLayout::FIRST_TEXTURE_BINDING) as usize;
                    let view = match (data.vertex_reads[index], data.textures[index]) {
                        (true, Some(TextureLink::Render(id))) => self.vertex_inputs.sample(
                            device,
                            textures.encoder,
                            id,
                            &textures.targets.get(id)?.texture,
                        ),
                        (_, link) => sample_texture(
                            link,
                            textures.images,
                            textures.targets,
                            (&self.black, &self.sampler),
                        )?
                        .0
                        .clone(),
                    };
                    views[index] = Some(view);
                }
            }
            if self
                .groups
                .get(&key)
                .is_some_and(|cached| cached.matches(&data, [base_map, emissive_map], &views))
            {
                continue;
            }
            let mut entries = Vec::from(map_entries(base_map, emissive_map));
            if let Some(uniform) = &data.params.uniform {
                entries.push(wgpu::BindGroupEntry {
                    binding: MaterialShaderLayout::UNIFORM_BINDING,
                    resource: uniform.as_entire_binding(),
                });
            }
            entries.extend(views.iter().enumerate().filter_map(|(index, view)| {
                Some(wgpu::BindGroupEntry {
                    binding: MaterialShaderLayout::FIRST_TEXTURE_BINDING + index as u32,
                    resource: wgpu::BindingResource::TextureView(view.as_ref()?),
                })
            }));
            if data.schema.sampler {
                entries.push(wgpu::BindGroupEntry {
                    binding: MaterialShaderLayout::SAMPLER_BINDING,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                });
            }
            let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("phi_game_material_group"),
                layout: data.layout,
                entries: &entries,
            });
            self.groups.insert(
                key,
                GameMaterialGroup {
                    group,
                    layout: data.layout.clone(),
                    uniform: data.params.uniform.clone(),
                    maps: [base_map, emissive_map]
                        .map(|(view, sampler)| (view.clone(), sampler.clone())),
                    textures: views,
                },
            );
        }
        self.groups.retain(|material, _| used.contains(material));
        self.vertex_inputs.retain_used();
        Ok(())
    }

    pub(super) fn get(
        &self,
        material: DrawMaterial,
        pass: Option<DepthPass>,
    ) -> Option<&wgpu::BindGroup> {
        self.groups.get(&(material, pass)).map(|group| &group.group)
    }

    pub(super) fn clear(&mut self) {
        self.groups.clear();
        self.vertex_inputs.clear();
    }
}
