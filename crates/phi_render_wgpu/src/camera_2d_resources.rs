use bytemuck::{Pod, Zeroable};
use phi_render::Camera2DDesc;
use phi_scene::CameraClear;
use wgpu::util::DeviceExt;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Camera2DUniform {
    view_pos: [f32; 2],
    half_size: [f32; 2],
    clear_color: [f32; 4],
}

pub(crate) struct Camera2DResources {
    buffer: wgpu::Buffer,
    pub(crate) group: wgpu::BindGroup,
}

impl Camera2DResources {
    pub(crate) fn layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("phi_cam_bgl"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        })
    }

    pub(crate) fn new(device: &wgpu::Device, layout: &wgpu::BindGroupLayout) -> Self {
        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("phi_camera_buf"),
            contents: bytemuck::bytes_of(&Camera2DUniform {
                view_pos: [0.0, 0.0],
                half_size: [16.0, 9.0],
                clear_color: [0.0; 4],
            }),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("phi_cam_bg"),
            layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        });
        Self { buffer, group }
    }

    pub(crate) fn write(&self, queue: &wgpu::Queue, camera: &Camera2DDesc, size: (u32, u32)) {
        let aspect = size.0 as f32 / size.1.max(1) as f32;
        queue.write_buffer(
            &self.buffer,
            0,
            bytemuck::bytes_of(&Camera2DUniform {
                view_pos: camera.position.to_array(),
                half_size: [camera.half_height * aspect, camera.half_height],
                // Only the background of a colour clear reads it. A sky clear draws the sky.
                clear_color: match camera.clear {
                    CameraClear::Color(color) => color.to_array(),
                    CameraClear::Sky => [0.0; 4],
                },
            }),
        );
    }
}
