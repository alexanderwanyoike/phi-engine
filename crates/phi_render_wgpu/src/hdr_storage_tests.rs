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
    let (tx, rx) = std::sync::mpsc::channel();
    readback
        .slice(..)
        .map_async(wgpu::MapMode::Read, move |result| {
            tx.send(result).unwrap();
        });
    renderer.instance.poll_all(true);
    rx.recv().unwrap().unwrap();
    let mapped = readback.slice(..).get_mapped_range().unwrap();
    let value: &[f32] = bytemuck::cast_slice(&mapped);
    assert_eq!(value, &[65504.0, 7.0, 0.0, 1.0]);
}
