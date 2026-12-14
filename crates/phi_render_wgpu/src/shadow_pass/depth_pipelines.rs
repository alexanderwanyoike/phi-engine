use super::FORMAT;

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
