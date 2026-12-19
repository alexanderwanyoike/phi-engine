use std::sync::Arc;

use phi_render::{
    FrameDesc, MaterialParamSlot, MaterialShaderLayout as Layout, RenderTextureDesc, ShaderError,
};
use phi_scene::{GameMaterial, MaterialParams, TextureLink};

use crate::{
    frame_textures::FrameTextures,
    material_bindings::{map_entries, sample_texture, TextureSample},
    pass_3d::game_material_values::{check_names, GameMaterialGpuParams, PackedMaterialParams},
    ImageColorSpace, RenderError,
};

/// The params of the game sky: the file params with the scene params over them.
pub(super) struct SkyParams {
    values: Arc<MaterialParams<TextureLink>>,
    targets: Vec<RenderTextureDesc>,
    gpu: GameMaterialGpuParams,
}

impl SkyParams {
    pub(super) fn pack(
        device: &wgpu::Device,
        asset: &GameMaterial,
        schema: &Layout,
        frame: &FrameDesc,
    ) -> Result<Self, ShaderError> {
        let packed = check_names(std::iter::once(schema), asset.params())
            .and_then(|()| check_names(std::iter::once(schema), &frame.sky.params))
            .and_then(|()| {
                PackedMaterialParams::defaults(asset.params(), schema, &frame.render_textures)
            })
            .and_then(|packed| packed.with_overrides(schema, &frame.sky.params))
            .map_err(|error| ShaderError::at_file(asset.path(), error.to_string()))?;
        Ok(Self {
            values: frame.sky.params.clone(),
            targets: frame.render_textures.clone(),
            gpu: GameMaterialGpuParams::new(device, packed),
        })
    }

    pub(super) fn matches(&self, frame: &FrameDesc) -> bool {
        Arc::ptr_eq(&self.values, &frame.sky.params) && self.targets == frame.render_textures
    }

    /// Uploads the param images and makes the group 3 bind group.
    pub(super) fn group(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        textures: &mut FrameTextures<'_>,
        (layout, schema): (&wgpu::BindGroupLayout, &Layout),
        fallback: TextureSample<'_>,
    ) -> Result<wgpu::BindGroup, RenderError> {
        for link in self.gpu.packed.textures.iter().flatten() {
            if let TextureLink::Image(handle) = link {
                textures.images.upload(
                    device,
                    queue,
                    &frame.assets.images,
                    *handle,
                    ImageColorSpace::Srgb,
                )?;
            }
        }
        let mut entries = Vec::from(map_entries(fallback, fallback));
        if let Some(uniform) = &self.gpu.uniform {
            entries.push(wgpu::BindGroupEntry {
                binding: Layout::UNIFORM_BINDING,
                resource: uniform.as_entire_binding(),
            });
        }
        for slot in schema.params.values() {
            if let MaterialParamSlot::Texture { binding } = *slot {
                let index = (binding - Layout::FIRST_TEXTURE_BINDING) as usize;
                let (view, _) = sample_texture(
                    self.gpu.packed.textures[index],
                    textures.images,
                    textures.targets,
                    fallback,
                )?;
                entries.push(wgpu::BindGroupEntry {
                    binding,
                    resource: wgpu::BindingResource::TextureView(view),
                });
            }
        }
        if schema.sampler {
            entries.push(wgpu::BindGroupEntry {
                binding: Layout::SAMPLER_BINDING,
                resource: wgpu::BindingResource::Sampler(fallback.1),
            });
        }
        Ok(device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("phi_game_sky_params"),
            layout,
            entries: &entries,
        }))
    }
}
