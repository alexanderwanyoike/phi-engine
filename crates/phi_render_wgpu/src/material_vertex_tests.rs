use super::{screenshot_gpu, HeadlessRenderer};
use phi_core::Vec3;
use phi_render::RenderLevel;
use wgpu::util::DeviceExt;

const RIGID: &str = include_str!(concat!(env!("OUT_DIR"), "/material_vertex_probe-full.wgsl"));
const SKINNED: &str = include_str!(concat!(
    env!("OUT_DIR"),
    "/material_vertex_probe-full-skinned.wgsl"
));
const OUTPUT_SIZE: u64 = 7 * 16;

fn probe(renderer: &HeadlessRenderer, source: &str, joint: Option<&[f32; 16]>) -> [[f32; 4]; 7] {
    let (device, queue) = (&renderer.device, &renderer.queue);
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("Material vertex probe"),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("Material vertex probe"),
        layout: None,
        module: &module,
        entry_point: Some("test_material_vertex"),
        compilation_options: Default::default(),
        cache: None,
    });
    let output = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: OUTPUT_SIZE,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: OUTPUT_SIZE,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let joint_buffer = joint.map(|matrix| {
        device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(matrix),
            usage: wgpu::BufferUsages::STORAGE,
        })
    });
    let mut entries = vec![wgpu::BindGroupEntry {
        binding: 0,
        resource: output.as_entire_binding(),
    }];
    if let Some(joints) = &joint_buffer {
        entries.push(wgpu::BindGroupEntry {
            binding: 5,
            resource: joints.as_entire_binding(),
        });
    }
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &entries,
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&output, 0, &readback, 0, OUTPUT_SIZE);
    queue.submit([encoder.finish()]);
    let (tx, rx) = std::sync::mpsc::channel();
    readback
        .slice(..)
        .map_async(wgpu::MapMode::Read, move |result| {
            tx.send(result).unwrap();
        });
    renderer.gpu.poll_wait();
    rx.recv().unwrap().unwrap();
    let mapped = readback.slice(..).get_mapped_range().unwrap();
    bytemuck::cast_slice::<u8, [f32; 4]>(&mapped)
        .try_into()
        .unwrap()
}

#[test]
fn the_material_vertex_hook_gets_the_packed_attributes_after_skinning() {
    let Some(gpu) = screenshot_gpu() else {
        return;
    };
    let renderer = HeadlessRenderer::new_with_adapter(16, 16, Some(RenderLevel::Full), &gpu)
        .expect("Full renderer");
    let rigid = probe(&renderer, RIGID, None);
    assert_eq!(rigid[0], [7.0, 12.0, 19.0, 1.0]);
    assert_eq!(rigid[1], [0.0, 1.0, 0.0, 1.0]);
    let expected_rigid = Vec3::new(0.5, 1.0 / 3.0, -0.25).normalize();
    assert!(Vec3::from_slice(&rigid[2][..3]).abs_diff_eq(expected_rigid, 1e-6));
    assert_eq!(rigid[3], [0.25, 0.5, 0.75, 0.5]);
    assert_eq!(rigid[4], [0.25, 0.75, 0.0, 1.0]);
    // The tangent turns with the basis, and a mirrored basis changes the sign of w.
    assert_eq!(rigid[5], [1.0, 0.0, 0.0, -1.0]);
    assert_eq!(rigid[6], [-1.0, 0.0, 0.0, 1.0]);

    // The bone applies a different translation and a quarter-turn about Z.
    let joint = [
        0.0, 2.0, 0.0, 0.0, -3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 4.0, 0.0, -5.0, 6.0, 7.0, 1.0,
    ];
    let skinned = probe(&renderer, SKINNED, Some(&joint));
    assert_eq!(skinned[0], [-11.0, 8.0, 19.0, 1.0]);
    assert_eq!(skinned[1], [-1.0, 0.0, 0.0, 1.0]);
    let expected_skinned = Vec3::new(-1.0 / 3.0, 0.5, -0.25).normalize();
    assert!(Vec3::from_slice(&skinned[2][..3]).abs_diff_eq(expected_skinned, 1e-6));
    assert_eq!(skinned[3..5], rigid[3..5]);
    // The skin basis turns the tangent a quarter turn about Z, and the model has no effect.
    assert!(Vec3::from_slice(&skinned[5][..3]).abs_diff_eq(Vec3::Y, 1e-6));
    assert_eq!(skinned[5][3], -1.0);
    assert_eq!(skinned[6], skinned[5]);
}
