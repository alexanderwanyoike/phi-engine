use crate::game_shader::{shader_for, FrameInputs, ShaderUse};
use crate::material_bindings::{map_entries, sample_texture, MAP_COUNT};
use crate::pass_3d::game_material_values::{
    material_bind_group_layout, GameMaterialGpuParams, PackedMaterialParams,
};
use crate::{ImageColorSpace, RenderError};
use phi_render::{
    FrameDesc, MaterialParamSlot, MaterialShaderLayout as Layout, RenderLevel, ShaderError,
};
use phi_scene::GameMaterial;

use super::{ScreenContext, ScreenPass};

pub(super) struct Effect {
    pub pipeline: wgpu::RenderPipeline,
    pub inputs: FrameInputs,
    layout: Option<wgpu::BindGroupLayout>,
    schema: Layout,
    params: GameMaterialGpuParams,
}

impl Effect {
    pub(super) fn new(
        device: &wgpu::Device,
        frame_layout: &wgpu::BindGroupLayout,
        material: &GameMaterial,
        level: RenderLevel,
        format: wgpu::TextureFormat,
        frame: &FrameDesc,
    ) -> Result<Self, ShaderError> {
        let shader = shader_for(material.shader(), ShaderUse::Screen, level)?;
        let schema = shader.material_layout().clone();
        for name in material.params().keys() {
            if !schema.params.contains_key(name) {
                return Err(ShaderError::at_file(
                    material.path(),
                    format!("unknown screen parameter {name:?}"),
                ));
            }
        }
        let packed =
            PackedMaterialParams::defaults(material.params(), &schema, &frame.render_textures)
                .map_err(|error| ShaderError::at_file(material.path(), error.to_string()))?;
        #[cfg(not(target_arch = "wasm32"))]
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let layout = material_bind_group_layout(device, &schema);
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_screen_layout"),
            bind_group_layouts: &[Some(frame_layout), None, None, layout.as_ref()],
            immediate_size: 0,
        });
        let code = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("phi_screen_shader"),
            source: wgpu::ShaderSource::Wgsl(shader.wgsl().into()),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("phi_screen_effect"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &code,
                entry_point: Some("vs_fullscreen"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &code,
                entry_point: Some("fs_screen"),
                targets: &[Some(format.into())],
                compilation_options: Default::default(),
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(error) = pollster::block_on(scope.pop()) {
            return Err(ShaderError::at_file(
                material.shader().path(),
                error.to_string(),
            ));
        }
        Ok(Self {
            pipeline,
            inputs: shader.frame_inputs(),
            layout,
            schema,
            params: GameMaterialGpuParams::new(device, packed),
        })
    }

    pub(super) fn upload_images(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        images: &mut crate::TextureStore,
    ) -> Result<(), RenderError> {
        for link in self.params.packed.textures.iter().flatten() {
            if let phi_scene::TextureLink::Image(handle) = link {
                images.upload(
                    device,
                    queue,
                    &frame.assets.images,
                    *handle,
                    crate::ImageColorSpace::Srgb,
                )?;
            }
        }
        Ok(())
    }

    pub(super) fn bindings(
        &self,
        screen: &ScreenPass,
        context: &ScreenContext<'_>,
    ) -> Result<Option<wgpu::BindGroup>, RenderError> {
        let Some(layout) = &self.layout else {
            return Ok(None);
        };
        let fallback = (&screen.black, &screen.sampler);
        let mut entries = Vec::from(map_entries([fallback; MAP_COUNT]));
        if let Some(uniform) = &self.params.uniform {
            entries.push(wgpu::BindGroupEntry {
                binding: Layout::UNIFORM_BINDING,
                resource: uniform.as_entire_binding(),
            });
        }
        for slot in self.schema.params.values() {
            if let MaterialParamSlot::Texture { binding } = *slot {
                let index = (binding - Layout::FIRST_TEXTURE_BINDING) as usize;
                let view = sample_texture(
                    self.params.packed.textures[index],
                    ImageColorSpace::Srgb,
                    context.images,
                    context.targets,
                    fallback,
                )?
                .0;
                entries.push(wgpu::BindGroupEntry {
                    binding,
                    resource: wgpu::BindingResource::TextureView(view),
                });
            }
        }
        if self.schema.sampler {
            entries.push(wgpu::BindGroupEntry {
                binding: Layout::SAMPLER_BINDING,
                resource: wgpu::BindingResource::Sampler(&screen.sampler),
            });
        }
        Ok(Some(context.device.create_bind_group(
            &wgpu::BindGroupDescriptor {
                label: Some("phi_screen_params"),
                layout,
                entries: &entries,
            },
        )))
    }
}
