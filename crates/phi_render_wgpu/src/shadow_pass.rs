use bytemuck::{Pod, Zeroable};
use phi_render::{FrameDesc, RenderLevel, ShadowQuality};

use crate::joint_buffer::JointBuffer;
use crate::point_shadow::{point_shadow_projections, selected_point_lights, MAX_POINT_SHADOWS};
use crate::shadow_atlas_layout::{ShadowAtlasLayout, ShadowSlot, POINT_FACE_COUNT};
use crate::spot_shadow::{selected_spot_lights, SpotProjection, MAX_SPOT_SHADOWS};
use crate::sun_projection::{cascade_depths, SunProjection, MAX_CASCADES};

const MAX_SHADOW_SLOTS: usize =
    MAX_CASCADES + MAX_POINT_SHADOWS * POINT_FACE_COUNT + MAX_SPOT_SHADOWS;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct ShadowViewUniform {
    view_proj: [[f32; 4]; 4],
    size: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct CascadeUniform {
    clip_from_world: [[f32; 4]; 4],
    atlas_origin: [f32; 2],
    slot_side: f32,
    normal_offset: f32,
    near: f32,
    far: f32,
    padding: [f32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct LocalMapUniform {
    clip_from_world: [[f32; 4]; 4],
    atlas_origin: [f32; 2],
    slot_side: f32,
    padding: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct PointShadowUniform {
    light_index: u32,
    depth_bias: f32,
    normal_bias: f32,
    padding: f32,
    faces: [LocalMapUniform; POINT_FACE_COUNT],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct SpotShadowUniform {
    light_index: u32,
    depth_bias: f32,
    normal_bias: f32,
    padding: f32,
    map: LocalMapUniform,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct ShadowUniform {
    camera_depth: [f32; 4],
    inverse_atlas_size: f32,
    depth_bias: f32,
    quality: u32,
    cascade_count: u32,
    cascades: [CascadeUniform; MAX_CASCADES],
    local_count: [u32; 4],
    points: [PointShadowUniform; MAX_POINT_SHADOWS],
    spots: [SpotShadowUniform; MAX_SPOT_SHADOWS],
}

pub(crate) struct ShadowPass {
    buffer: wgpu::Buffer,
    depth_buffers: [wgpu::Buffer; MAX_SHADOW_SLOTS],
    depth_layouts: [wgpu::BindGroupLayout; 2],
    depth_groups: [[wgpu::BindGroup; MAX_SHADOW_SLOTS]; 2],
    depth_pipelines: [wgpu::RenderPipeline; 2],
    sampler: wgpu::Sampler,
    atlas: wgpu::TextureView,
    size: u32,
    slots: Vec<ShadowSlot>,
}

impl ShadowPass {
    pub(crate) fn new(
        device: &wgpu::Device,
        sources: [&str; 2],
        vertices: &[Option<wgpu::VertexBufferLayout<'_>>],
        joints: &JointBuffer,
        level: RenderLevel,
    ) -> Self {
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("phi_shadow_uniform"),
            size: std::mem::size_of::<ShadowUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let depth_layouts = [false, true].map(|skinned| {
            device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("phi_shadow_depth_layout"),
                entries: &[uniform_entry::<ShadowViewUniform>(
                    wgpu::ShaderStages::VERTEX,
                )]
                .into_iter()
                .chain(skinned.then(|| JointBuffer::layout_entry(level)))
                .collect::<Vec<_>>(),
            })
        });
        let depth_buffers = std::array::from_fn(|_| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("phi_shadow_depth_uniform"),
                size: std::mem::size_of::<ShadowViewUniform>() as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            })
        });
        let depth_groups = [false, true].map(|skinned| {
            depth_groups(
                device,
                &depth_layouts[usize::from(skinned)],
                &depth_buffers,
                skinned.then_some(joints),
            )
        });
        let shaders = sources.map(|source| {
            device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("phi_shadow_depth_shader"),
                source: wgpu::ShaderSource::Wgsl(source.into()),
            })
        });
        let depth_pipelines =
            make_depth_pipelines(device, &shaders, &depth_layouts, vertices, None);

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("phi_shadow_compare"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let size = 1;
        let atlas = make_atlas(device, size);
        Self {
            buffer,
            depth_buffers,
            depth_layouts,
            depth_groups,
            depth_pipelines,
            sampler,
            atlas,
            size,
            slots: Vec::with_capacity(MAX_SHADOW_SLOTS),
        }
    }

    pub(crate) fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        level: RenderLevel,
        aspect: f32,
    ) {
        self.slots.clear();
        let quality = match frame.graphics.shadow_quality {
            ShadowQuality::Off => 0,
            ShadowQuality::Low => 1,
            ShadowQuality::High => 2,
        };
        let mut uniform = ShadowUniform::zeroed();
        if quality > 0 {
            let layout = ShadowAtlasLayout::new(
                level,
                frame.graphics.shadow_atlas_size,
                device.limits().max_texture_dimension_2d,
            );
            uniform.quality = quality;
            if frame.sun.shadows {
                let camera = frame.camera_3d;
                let camera_forward = (camera.target - camera.position).normalize_or_zero();
                uniform.camera_depth = camera_forward
                    .extend(-camera_forward.dot(camera.position))
                    .to_array();
                uniform.depth_bias = frame.sun.shadow_depth_bias;
                for (index, depth) in cascade_depths(layout.sun_slot_count()).enumerate() {
                    let Some(slot) = layout.sun_slot(index as u32) else {
                        break;
                    };
                    let Some(projection) =
                        SunProjection::fit(frame, aspect, depth.clone(), slot.side)
                    else {
                        break;
                    };
                    let clip_from_world = projection.clip_from_world.to_cols_array_2d();
                    uniform.cascades[index] = CascadeUniform {
                        clip_from_world,
                        atlas_origin: slot.origin.map(|coordinate| coordinate as f32),
                        slot_side: slot.side as f32,
                        normal_offset: projection.normal_offset(frame.sun.shadow_normal_bias),
                        near: depth.start,
                        far: depth.end,
                        padding: [0.0; 2],
                    };
                    self.write_view(queue, slot, clip_from_world);
                }
                uniform.cascade_count = self.slots.len() as u32;
            }
            for (index, light_index) in selected_point_lights(frame, level).into_iter().enumerate()
            {
                let light = &frame.point_lights[light_index];
                let Some(first_slot) = layout.point_slot(index as u32, 0) else {
                    break;
                };
                // Bevy 0.18.1 light.rs scales the bias at one world unit from the light.
                let normal_bias = light.shadow_normal_bias
                    * (2.0 / first_slot.side as f32)
                    * std::f32::consts::SQRT_2;
                let mut point = PointShadowUniform {
                    light_index: light_index as u32,
                    depth_bias: light.shadow_depth_bias,
                    normal_bias,
                    ..PointShadowUniform::zeroed()
                };
                for (face, projection) in point_shadow_projections(light.position, light.range())
                    .into_iter()
                    .enumerate()
                {
                    let slot = layout
                        .point_slot(index as u32, face as u32)
                        .expect("a point light has six atlas slots");
                    point.faces[face] = self.write_local_map(queue, slot, projection);
                }
                uniform.points[index] = point;
                uniform.local_count[0] += 1;
            }
            for light_index in selected_spot_lights(frame, level) {
                let light = &frame.spot_lights[light_index];
                let index = uniform.local_count[1];
                let Some(slot) = layout.spot_slot(index) else {
                    break;
                };
                let Some(projection) =
                    SpotProjection::fit(light, slot.side, frame.graphics.shadow_quality)
                else {
                    continue;
                };
                uniform.spots[index as usize] = SpotShadowUniform {
                    light_index: (frame.point_lights.len() + light_index) as u32,
                    depth_bias: light.shadow_depth_bias,
                    normal_bias: projection.normal_offset_per_unit,
                    padding: 0.0,
                    map: self.write_local_map(queue, slot, projection.clip_from_world),
                };
                uniform.local_count[1] += 1;
            }
            if !self.slots.is_empty() {
                self.resize(device, layout.side());
                uniform.inverse_atlas_size = (self.size as f32).recip();
            }
        }
        queue.write_buffer(&self.buffer, 0, bytemuck::bytes_of(&uniform));
    }

    fn write_local_map(
        &mut self,
        queue: &wgpu::Queue,
        slot: ShadowSlot,
        projection: phi_core::Mat4,
    ) -> LocalMapUniform {
        let clip_from_world = projection.to_cols_array_2d();
        self.write_view(queue, slot, clip_from_world);
        LocalMapUniform {
            clip_from_world,
            atlas_origin: slot.origin.map(|coordinate| coordinate as f32),
            slot_side: slot.side as f32,
            padding: 0.0,
        }
    }

    fn write_view(&mut self, queue: &wgpu::Queue, slot: ShadowSlot, view_proj: [[f32; 4]; 4]) {
        let side = slot.side as f32;
        let uniform = ShadowViewUniform {
            view_proj,
            size: [side, side, 0.0, 0.0],
        };
        queue.write_buffer(
            &self.depth_buffers[self.slots.len()],
            0,
            bytemuck::bytes_of(&uniform),
        );
        self.slots.push(slot);
    }

    pub(crate) fn begin<'a>(
        &self,
        encoder: &'a mut wgpu::CommandEncoder,
    ) -> Option<wgpu::RenderPass<'a>> {
        if self.slots.is_empty() {
            return None;
        }
        let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("phi_shadow_depth_pass"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.atlas,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        Some(pass)
    }

    pub(crate) fn slot_count(&self) -> usize {
        self.slots.len()
    }

    pub(crate) fn set_slot(&self, pass: &mut wgpu::RenderPass<'_>, index: usize) {
        let slot = self.slots[index];
        pass.set_viewport(
            slot.origin[0] as f32,
            slot.origin[1] as f32,
            slot.side as f32,
            slot.side as f32,
            0.0,
            1.0,
        );
    }

    pub(crate) fn bind_draw(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        index: usize,
        offset: Option<u32>,
        pipeline: Option<&wgpu::RenderPipeline>,
    ) {
        let variant = usize::from(offset.is_some());
        pass.set_pipeline(pipeline.unwrap_or(&self.depth_pipelines[variant]));
        match offset {
            Some(offset) => pass.set_bind_group(0, &self.depth_groups[variant][index], &[offset]),
            None => pass.set_bind_group(0, &self.depth_groups[variant][index], &[]),
        }
    }

    #[cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]
    pub(crate) fn depth_layouts(&self) -> &[wgpu::BindGroupLayout; 2] {
        &self.depth_layouts
    }

    pub(crate) fn replace_skin_groups(&mut self, device: &wgpu::Device, joints: &JointBuffer) {
        self.depth_groups[1] = depth_groups(
            device,
            &self.depth_layouts[1],
            &self.depth_buffers,
            Some(joints),
        );
    }

    pub(crate) fn sample_layout_entries() -> [wgpu::BindGroupLayoutEntry; 3] {
        [
            uniform_entry::<ShadowUniform>(wgpu::ShaderStages::FRAGMENT),
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    multisampled: false,
                    view_dimension: wgpu::TextureViewDimension::D2,
                    sample_type: wgpu::TextureSampleType::Depth,
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 2,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                count: None,
            },
        ]
    }

    pub(crate) fn atlas(&self) -> &wgpu::TextureView {
        &self.atlas
    }

    pub(crate) fn sample_entries(&self) -> [wgpu::BindGroupEntry<'_>; 3] {
        [
            wgpu::BindGroupEntry {
                binding: 0,
                resource: self.buffer.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(&self.atlas),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(&self.sampler),
            },
        ]
    }

    fn resize(&mut self, device: &wgpu::Device, size: u32) {
        if size != self.size {
            self.atlas = make_atlas(device, size);
            self.size = size;
        }
    }
}

pub(crate) fn make_depth_pipelines(
    device: &wgpu::Device,
    shaders: &[wgpu::ShaderModule; 2],
    depth_layouts: &[wgpu::BindGroupLayout; 2],
    vertices: &[Option<wgpu::VertexBufferLayout<'_>>],
    material: Option<&wgpu::BindGroupLayout>,
) -> [wgpu::RenderPipeline; 2] {
    [0, 1].map(|variant| {
        let groups = [Some(&depth_layouts[variant]), None, None, material];
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_shadow_depth_pipeline_layout"),
            bind_group_layouts: if material.is_some() {
                &groups
            } else {
                &groups[..1]
            },
            immediate_size: 0,
        });
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("phi_shadow_depth_pipeline"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shaders[variant],
                entry_point: Some("vs_main"),
                buffers: &vertices[..2 + variant],
                compilation_options: Default::default(),
            },
            fragment: None,
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::LessEqual),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        })
    })
}

fn depth_groups(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    buffers: &[wgpu::Buffer; MAX_SHADOW_SLOTS],
    joints: Option<&JointBuffer>,
) -> [wgpu::BindGroup; MAX_SHADOW_SLOTS] {
    std::array::from_fn(|index| {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("phi_shadow_depth_group"),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buffers[index].as_entire_binding(),
            }]
            .into_iter()
            .chain(joints.map(JointBuffer::entry))
            .collect::<Vec<_>>(),
        })
    })
}

fn uniform_entry<T>(visibility: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding: 0,
        visibility,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: wgpu::BufferSize::new(std::mem::size_of::<T>() as u64),
        },
        count: None,
    }
}

fn make_atlas(device: &wgpu::Device, size: u32) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("phi_shadow_atlas"),
            size: wgpu::Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}
