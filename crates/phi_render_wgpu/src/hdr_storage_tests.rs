use super::{screenshot_gpu, HeadlessRenderer};
use phi_render::RenderLevel;

#[test]
fn full_scene_radiance_fits_the_half_float_target_before_storage() {
    let Some(gpu) = screenshot_gpu() else {
        return;
    };
    let renderer = HeadlessRenderer::new_with_adapter(16, 16, Some(RenderLevel::Full), &gpu)
        .expect("Full renderer");
    assert_eq!(renderer.caps().level, RenderLevel::Full);
    let device = &renderer.device;
    // Probe the generated scene output as f32, before a driver can saturate its f16 writes.
    let source = format!(
        "{}\n{}",
        include_str!(concat!(env!("OUT_DIR"), "/pbr3d-full.wgsl")),
        r#"
@group(0) @binding(1) var<storage, read_write> probe: array<vec4<f32>>;
@compute @workgroup_size(1)
fn test_hdr_output() {
    probe[0] = package__1scene_color__1scene_color(vec3<f32>(126800.0, 7.0, 0.0), 1.0, vec2<f32>(0.0));
}
"#
    );
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("HDR output probe"),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("HDR output probe"),
        layout: None,
        module: &module,
        entry_point: Some("test_hdr_output"),
        compilation_options: Default::default(),
        cache: None,
    });
    let output = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 16,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 16,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[wgpu::BindGroupEntry {
            binding: 1,
            resource: output.as_entire_binding(),
        }],
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&output, 0, &readback, 0, 16);
    renderer.queue.submit([encoder.finish()]);
    assert_eq!(
        read_float_pixel(&renderer, &readback),
        [65504.0, 7.0, 0.0, 1.0]
    );
}

fn read_float_pixel(renderer: &HeadlessRenderer, readback: &wgpu::Buffer) -> [f32; 4] {
    let (tx, rx) = std::sync::mpsc::channel();
    readback
        .slice(..)
        .map_async(wgpu::MapMode::Read, move |result| {
            tx.send(result).unwrap();
        });
    renderer.instance.poll_all(true);
    rx.recv().unwrap().unwrap();
    let mapped = readback.slice(..).get_mapped_range().unwrap();
    bytemuck::cast_slice::<u8, f32>(&mapped)[..4]
        .try_into()
        .unwrap()
}

#[test]
fn full_bloom_prefilter_respects_the_mip_dependent_limit_before_storage() {
    use wgpu::util::DeviceExt;
    let Some(gpu) = screenshot_gpu() else {
        return;
    };
    let renderer = HeadlessRenderer::new_with_adapter(16, 16, Some(RenderLevel::Full), &gpu)
        .expect("Full renderer");
    assert_eq!(renderer.caps().level, RenderLevel::Full);
    let (device, queue) = (&renderer.device, &renderer.queue);
    let size = wgpu::Extent3d {
        width: 1,
        height: 1,
        depth_or_array_layers: 1,
    };
    let texture = |format, usage| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        })
    };
    let input = texture(
        wgpu::TextureFormat::Rgba16Float,
        wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
    );
    // These binary16 channel values represent 32768, 16384, 1024 and 1.
    let bright = [0x7800_u16, 0x7400, 0x6400, 0x3c00];
    queue.write_texture(
        input.as_image_copy(),
        bytemuck::cast_slice(&bright),
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(8),
            rows_per_image: Some(1),
        },
        size,
    );
    let input_view = input.create_view(&Default::default());
    let output = texture(
        wgpu::TextureFormat::Rgba32Float,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
    );
    let output_view = output.create_view(&Default::default());
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    });
    // Use the actual Full prefilter shader, but write the result to an f32 target.
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(
            include_str!(concat!(env!("OUT_DIR"), "/bloom-full.wgsl")).into(),
        ),
    });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: None,
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs_fullscreen"),
            buffers: &[],
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs_prefilter"),
            targets: &[Some(wgpu::ColorTargetState {
                format: wgpu::TextureFormat::Rgba32Float,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    });
    for mips in [3, 5] {
        let cap = 65000.0 / mips as f32;
        let uniform = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(&[1.0_f32, 1.0, 0.0, 0.0, 1.0, 1.0, cap, 0.0]),
            usage: wgpu::BufferUsages::UNIFORM,
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&input_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: uniform.as_entire_binding(),
                },
            ],
        });
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 256,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &output_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &group, &[]);
            pass.draw(0..3, 0..1);
        }
        encoder.copy_texture_to_buffer(
            output.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(256),
                    rows_per_image: Some(1),
                },
            },
            size,
        );
        queue.submit([encoder.finish()]);
        let pixel = read_float_pixel(&renderer, &readback);
        assert_eq!(
            pixel,
            [cap, 16384.0_f32.min(cap), 1024.0, 1.0],
            "{mips} mips"
        );
    }
}
