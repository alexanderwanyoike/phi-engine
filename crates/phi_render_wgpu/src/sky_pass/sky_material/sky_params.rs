use std::sync::Arc;

use phi_render::{
    FrameDesc, MaterialParamSlot, MaterialShaderLayout as Layout, RenderTextureDesc, ShaderError,
};
use phi_scene::{GameMaterial, MaterialParams, TextureLink};

use crate::{
    frame_textures::FrameTextures,
    material_bindings::{map_entries, sample_texture, TextureSample, MAP_COUNT},
    pass_3d::game_material_values::{check_names, GameMaterialGpuParams, PackedMaterialParams},
    ImageColorSpace, RenderError,
};

/// The params of the game sky: the file params with the scene params over them. A failed pack
/// stays until the params change, so the error shows once.
pub(super) struct SkyParams {
    values: Arc<MaterialParams<TextureLink>>,
    targets: Vec<RenderTextureDesc>,
    gpu: Result<GameMaterialGpuParams, ShaderError>,
}

impl SkyParams {
    pub(super) fn pack(
        device: &wgpu::Device,
        asset: &GameMaterial,
        schema: &Layout,
        frame: &FrameDesc,
    ) -> Self {
        let packed = check_names(std::iter::once(schema), asset.params())
            .and_then(|()| check_names(std::iter::once(schema), &frame.sky.params))
            .and_then(|()| {
                PackedMaterialParams::defaults(asset.params(), schema, &frame.render_textures)
            })
            .and_then(|packed| packed.with_overrides(schema, &frame.sky.params))
            .map_err(|error| ShaderError::at_file(asset.path(), error.to_string()));
        Self {
            values: frame.sky.params.clone(),
            targets: frame.render_textures.clone(),
            gpu: packed.map(|packed| GameMaterialGpuParams::new(device, packed)),
        }
    }

    pub(super) fn error(&self) -> Option<&ShaderError> {
        self.gpu.as_ref().err()
    }

    /// The asset versions of the param images, in the order of the texture slots.
    pub(super) fn image_versions(&self, frame: &FrameDesc) -> Vec<Option<u32>> {
        let Ok(gpu) = &self.gpu else {
            return Vec::new();
        };
        gpu.packed
            .textures
            .iter()
            .flatten()
            .filter_map(|link| match link {
                TextureLink::Image(handle) => Some(frame.assets.images.version(*handle)),
                _ => None,
            })
            .collect()
    }

    pub(super) fn matches(&self, frame: &FrameDesc) -> bool {
        Arc::ptr_eq(&self.values, &frame.sky.params) && self.targets == frame.render_textures
    }

    /// Uploads the param images and makes the group 3 bind group. `None` when the pack failed.
    pub(super) fn group(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        textures: &mut FrameTextures<'_>,
        (layout, schema): (&wgpu::BindGroupLayout, &Layout),
        fallback: TextureSample<'_>,
    ) -> Result<Option<wgpu::BindGroup>, RenderError> {
        let Ok(gpu) = &self.gpu else {
            return Ok(None);
        };
        for link in gpu.packed.textures.iter().flatten() {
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
        let mut entries = Vec::from(map_entries([fallback; MAP_COUNT]));
        if let Some(uniform) = &gpu.uniform {
            entries.push(wgpu::BindGroupEntry {
                binding: Layout::UNIFORM_BINDING,
                resource: uniform.as_entire_binding(),
            });
        }
        for slot in schema.params.values() {
            if let MaterialParamSlot::Texture { binding } = *slot {
                let index = (binding - Layout::FIRST_TEXTURE_BINDING) as usize;
                let (view, _) = sample_texture(
                    gpu.packed.textures[index],
                    ImageColorSpace::Srgb,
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
        Ok(Some(device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("phi_game_sky_params"),
            layout,
            entries: &entries,
        })))
    }
}
