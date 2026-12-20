use super::*;

impl HdrPipeline {
    pub(super) fn new_with_shaders(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        output_format: wgpu::TextureFormat,
        width: u32,
        height: u32,
        shaders: EngineShaders,
        msaa4_available: bool,
    ) -> Self {
        tracing::debug!(level = ?shaders.level, "Preparing engine shaders");
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("phi_linear_sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Linear,
            ..Default::default()
        });

        let target_config = SceneTargetConfig::new(shaders.level, output_format);

        let cam_bgl = Camera2DResources::layout(device);
        let camera_2d = Camera2DResources::new(device, &cam_bgl);

        let pp_buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("phi_pp_buf"),
            contents: bytemuck::bytes_of(&PostProcessUniform {
                bloom_intensity: 0.55,
                exposure: 1.12,
                saturation: 1.28,
                vibrance: 0.22,
                contrast: 1.06,
                bloom_enabled: 1,
                grade_in_scene: 0,
                tonemap: 0,
                target_size: [width as f32, height as f32],
                vignette: PostProcessSettings::default().vignette,
                raw_scene: 0,
            }),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let tonemap_bindings = TonemapBindings::new(device, queue, &pp_buf, &sampler);
        let forward_bgl =
            (shaders.level == RenderLevel::Standard).then_some(&tonemap_bindings.layout);
        let texture_forward = forward_bgl.map(|_| {
            let uniform = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("phi_linear_view_uniform"),
                contents: bytemuck::bytes_of(&PostProcessUniform {
                    raw_scene: 1,
                    ..PostProcessUniform::zeroed()
                }),
                usage: wgpu::BufferUsages::UNIFORM,
            });
            tonemap_bindings.group_for_uniform(device, &uniform, &sampler)
        });
        let pass_3d = Pass3D::new(
            device,
            queue,
            &shaders,
            target_config.format,
            forward_bgl,
            msaa4_available,
        );

        let bloom_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("phi_bloom_bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });

        let post_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("phi_post_bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });

        let bloom_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("phi_bloom_shader"),
            source: wgpu::ShaderSource::Wgsl(shaders.bloom.into()),
        });
        let post_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("phi_post_shader"),
            source: wgpu::ShaderSource::Wgsl(shaders.postprocess.into()),
        });
        let scene_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_scene_layout"),
            bind_group_layouts: &scene_bind_groups(&cam_bgl, forward_bgl),
            immediate_size: 0,
        });

        let forward_2d_depth = forward_bgl.as_ref().map(|_| wgpu::DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: Some(false),
            depth_compare: Some(wgpu::CompareFunction::Always),
            stencil: wgpu::StencilState::default(),
            bias: wgpu::DepthBiasState::default(),
        });
        let particles = ParticlePass::new(
            device,
            queue,
            &shaders,
            ParticleLayouts {
                scene: pass_3d.scene_buffer(),
                camera_2d: &cam_bgl,
                forward: forward_bgl,
            },
            target_config.format,
            forward_2d_depth.clone(),
            msaa4_available,
        );
        let background_pipeline = shaders.background2d.map(|source| {
            let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("phi_2d_background_shader"),
                source: wgpu::ShaderSource::Wgsl(source.into()),
            });
            SampledPipeline::new(
                device,
                wgpu::RenderPipelineDescriptor {
                    label: Some("phi_2d_background_pipeline"),
                    layout: Some(&scene_layout),
                    vertex: wgpu::VertexState {
                        module: &shader,
                        entry_point: Some("vs_main"),
                        buffers: &[],
                        compilation_options: Default::default(),
                    },
                    fragment: Some(wgpu::FragmentState {
                        module: &shader,
                        entry_point: Some("fs_main"),
                        targets: &[Some(wgpu::ColorTargetState {
                            format: target_config.format,
                            blend: None,
                            write_mask: wgpu::ColorWrites::ALL,
                        })],
                        compilation_options: Default::default(),
                    }),
                    primitive: wgpu::PrimitiveState::default(),
                    depth_stencil: forward_2d_depth.clone(),
                    multisample: wgpu::MultisampleState::default(),
                    multiview_mask: None,
                    cache: None,
                },
                msaa4_available,
            )
        });

        let sprites = SpritePass::new(
            device,
            &shaders,
            &cam_bgl,
            forward_bgl,
            target_config.format,
            forward_2d_depth,
            msaa4_available,
        );

        let bloom_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_bloom_layout"),
            bind_group_layouts: &[Some(&bloom_bgl)],
            immediate_size: 0,
        });

        let make_bloom_pipe = |label: &str, entry: &str, additive: bool| {
            let blend = if additive {
                Some(wgpu::BlendState {
                    color: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::One,
                        dst_factor: wgpu::BlendFactor::One,
                        operation: wgpu::BlendOperation::Add,
                    },
                    alpha: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::One,
                        dst_factor: wgpu::BlendFactor::One,
                        operation: wgpu::BlendOperation::Add,
                    },
                })
            } else {
                None
            };
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&bloom_layout),
                vertex: wgpu::VertexState {
                    module: &bloom_shader,
                    entry_point: Some("vs_fullscreen"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &bloom_shader,
                    entry_point: Some(entry),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: target_config.bloom_format(),
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            })
        };

        let prefilter_pipeline = make_bloom_pipe("phi_bloom_prefilter", "fs_prefilter", false);
        let downsample_pipeline = make_bloom_pipe("phi_bloom_downsample", "fs_downsample", false);
        let upsample_pipeline = make_bloom_pipe("phi_bloom_upsample", "fs_upsample", true);

        let post_tonemap = (shaders.level == RenderLevel::Full).then_some(&tonemap_bindings.layout);
        let post_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("phi_post_layout"),
            bind_group_layouts: &scene_bind_groups(&post_bgl, post_tonemap),
            immediate_size: 0,
        });

        let make_post_pipeline = |format| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("phi_post_pipeline"),
                layout: Some(&post_layout),
                vertex: wgpu::VertexState {
                    module: &post_shader,
                    entry_point: Some("vs_fullscreen"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &post_shader,
                    entry_point: Some("fs_main"),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: None,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            })
        };

        let post_pipeline = make_post_pipeline(output_format);
        let fxaa = FxaaPass::new(device, output_format, width, height, shaders.fxaa);
        let fxaa_post_pipeline =
            (fxaa.format() != output_format).then(|| make_post_pipeline(fxaa.format()));

        let mut ui_pass = UiPass::new(device, queue, output_format, &shaders, &tonemap_bindings);
        let scene_render_textures = match target_config.level {
            RenderLevel::Full => RenderTextureColour::Linear,
            _ => RenderTextureColour::ToneMapped,
        };
        let ui_scene_site = ui_pass.add_site(
            device,
            queue,
            &shaders,
            target_config.format,
            scene_render_textures,
        );
        let ui_emissive =
            UiEmissivePass::new(device, queue, &shaders, target_config.format, &mut ui_pass);
        let debug_lines = DebugLinePass::new(device, output_format, shaders.debug_lines);

        let targets = Self::create_targets(
            device,
            &sampler,
            &bloom_bgl,
            &post_bgl,
            &pp_buf,
            target_config.target_size(width, height),
            target_config,
        );

        let attachments = SceneAttachments::new(
            device,
            target_config.target_size(width, height),
            target_config.format,
            Msaa::Off,
            false,
        );
        let warm_pipeline_count = device.get_internal_counters().hal.render_pipelines.read();
        Self {
            output_format,
            target_config,
            device: device.clone(),
            pipeline_counts: Mutex::new((warm_pipeline_count, 0)),
            sampler,
            textures: crate::TextureStore::default(),
            pass_3d,
            render_textures: crate::render_texture_targets::RenderTextureTargets::new(device),
            texture_forward,
            texture_feedback: Default::default(),
            output_size: (width, height),
            camera_2d,
            pp_buf,
            tonemap_bindings,
            bloom_bgl,
            post_bgl,
            background_pipeline,
            sprites,
            particles,
            prefilter_pipeline,
            downsample_pipeline,
            upsample_pipeline,
            post_pipeline,
            fxaa_post_pipeline,
            #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
            screen: screen::ScreenPass::new(device, queue, target_config.level),
            fxaa,
            ui_pass,
            ui_scene_site,
            ui_emissive,
            debug_lines,
            ui_status: UiStatus::default(),
            targets,
            attachments,
            msaa4_available,
        }
    }
}
