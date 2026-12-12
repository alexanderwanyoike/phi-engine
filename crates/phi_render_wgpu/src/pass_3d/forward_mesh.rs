use phi_render::Vertex3D;

use crate::{
    mesh_draw::{MeshCull, MeshInstance3D},
    sampled_pipeline::SampledPipeline,
    skin_vertex::SkinVertex,
};

use super::{DEPTH_FORMAT, MESH_FORWARD_FRAGMENT, MESH_FORWARD_VERTEX};

pub(super) type MeshForwardPipelines = [[[SampledPipeline; 3]; 2]; 2];

const MESH_ATTRIBUTES: [wgpu::VertexAttribute; 5] = wgpu::vertex_attr_array![
    0 => Float32x3,
    1 => Float32x3,
    11 => Float32x4,
    12 => Float32x4,
    10 => Float32x4,
];
const INSTANCE_ATTRIBUTES: [wgpu::VertexAttribute; 9] = wgpu::vertex_attr_array![
    2 => Float32x4,
    3 => Float32x4,
    4 => Float32x4,
    5 => Float32x4,
    6 => Float32x4,
    7 => Float32x4,
    8 => Float32x4,
    9 => Uint32x4,
    13 => Uint32x4,
];

pub(super) fn mesh_vertex_layouts() -> [Option<wgpu::VertexBufferLayout<'static>>; 3] {
    [
        Some(wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex3D>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &MESH_ATTRIBUTES,
        }),
        Some(wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<MeshInstance3D>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &INSTANCE_ATTRIBUTES,
        }),
        Some(SkinVertex::layout()),
    ]
}

pub(super) struct ForwardMeshFactory {
    scene: [wgpu::BindGroupLayout; 2],
    forward: Option<wgpu::BindGroupLayout>,
    lighting: wgpu::BindGroupLayout,
}

impl ForwardMeshFactory {
    pub(super) fn new(
        scene_layouts: &[wgpu::BindGroupLayout; 2],
        forward_bgl: Option<&wgpu::BindGroupLayout>,
        lighting_bgl: &wgpu::BindGroupLayout,
    ) -> Self {
        Self {
            scene: scene_layouts.clone(),
            forward: forward_bgl.cloned(),
            lighting: lighting_bgl.clone(),
        }
    }

    pub(super) fn layouts(
        &self,
        device: &wgpu::Device,
        material: &wgpu::BindGroupLayout,
    ) -> [wgpu::PipelineLayout; 2] {
        std::array::from_fn(|variant| {
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("phi_pbr3d_layout"),
                bind_group_layouts: &[
                    Some(&self.scene[variant]),
                    self.forward.as_ref(),
                    Some(&self.lighting),
                    Some(material),
                ],
                immediate_size: 0,
            })
        })
    }

    pub(super) fn make(
        device: &wgpu::Device,
        layouts: &[wgpu::PipelineLayout; 2],
        shaders: &[wgpu::ShaderModule; 2],
        format: wgpu::TextureFormat,
        msaa4_available: bool,
    ) -> MeshForwardPipelines {
        let mesh_vertices = mesh_vertex_layouts();
        std::array::from_fn(|variant| {
            let shader = &shaders[variant];
            [false, true].map(|transparent| {
                MeshCull::ALL.map(|cull| {
                    SampledPipeline::new(
                        device,
                        wgpu::RenderPipelineDescriptor {
                            label: Some("phi_pbr3d_pipeline"),
                            layout: Some(&layouts[variant]),
                            vertex: wgpu::VertexState {
                                module: shader,
                                entry_point: Some(MESH_FORWARD_VERTEX),
                                buffers: &mesh_vertices[..2 + variant],
                                compilation_options: Default::default(),
                            },
                            fragment: Some(wgpu::FragmentState {
                                module: shader,
                                entry_point: Some(MESH_FORWARD_FRAGMENT),
                                targets: &[Some(wgpu::ColorTargetState {
                                    format,
                                    blend: transparent.then_some(wgpu::BlendState::ALPHA_BLENDING),
                                    write_mask: wgpu::ColorWrites::ALL,
                                })],
                                compilation_options: Default::default(),
                            }),
                            primitive: wgpu::PrimitiveState {
                                topology: wgpu::PrimitiveTopology::TriangleList,
                                cull_mode: cull.face(),
                                ..Default::default()
                            },
                            depth_stencil: Some(wgpu::DepthStencilState {
                                format: DEPTH_FORMAT,
                                depth_write_enabled: Some(!transparent),
                                depth_compare: Some(wgpu::CompareFunction::Less),
                                stencil: wgpu::StencilState::default(),
                                bias: wgpu::DepthBiasState::default(),
                            }),
                            multisample: wgpu::MultisampleState::default(),
                            multiview_mask: None,
                            cache: None,
                        },
                        msaa4_available,
                    )
                })
            })
        })
    }
}
