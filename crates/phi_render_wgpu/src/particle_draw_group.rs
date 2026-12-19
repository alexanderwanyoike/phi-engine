use std::num::NonZeroU64;

use crate::particle_batch::ParticleDrawUniform;

/// Group 3: the draw uniform with a dynamic offset.
pub(crate) fn draw_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("phi_particle_draw_layout"),
        entries: &[uniform_entry(wgpu::ShaderStages::VERTEX_FRAGMENT, true)],
    })
}

pub(crate) fn draw_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    buffer: &wgpu::Buffer,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("phi_particle_draw"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer,
                offset: 0,
                size: Some(uniform_size()),
            }),
        }],
    })
}

pub(crate) fn uniform_entry(
    visibility: wgpu::ShaderStages,
    dynamic: bool,
) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding: 0,
        visibility,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: dynamic,
            min_binding_size: dynamic.then(uniform_size),
        },
        count: None,
    }
}

fn uniform_size() -> NonZeroU64 {
    NonZeroU64::new(size_of::<ParticleDrawUniform>() as u64).expect("the uniform has a size")
}
