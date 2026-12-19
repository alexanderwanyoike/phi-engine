use std::num::NonZeroU64;

use crate::particle_batch::ParticleDrawUniform;
use crate::pass_3d::DEPTH_FORMAT;

/// The 1 by 1 depth texture and the sampler of group 3.
pub(crate) struct DepthInputs {
    pub(crate) empty: wgpu::TextureView,
    /// Standard reads the depth with a sampler, as `screen.wesl` does.
    sampler: Option<wgpu::Sampler>,
}

/// Group 3: the draw uniform, the depth of the opaque scene and, on Standard, its sampler.
pub(crate) fn draw_layout(device: &wgpu::Device, full: bool) -> wgpu::BindGroupLayout {
    let depth = wgpu::BindGroupLayoutEntry {
        binding: 1,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: if full {
                wgpu::TextureSampleType::Depth
            } else {
                wgpu::TextureSampleType::Float { filterable: false }
            },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    };
    let sampler = wgpu::BindGroupLayoutEntry {
        binding: 2,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::NonFiltering),
        count: None,
    };
    let uniform = uniform_entry(wgpu::ShaderStages::VERTEX_FRAGMENT, true);
    let entries = [uniform, depth, sampler];
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("phi_particle_draw_layout"),
        entries: if full { &entries[..2] } else { &entries },
    })
}

impl DepthInputs {
    pub(crate) fn new(device: &wgpu::Device, full: bool) -> Self {
        let empty = device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("phi_particle_empty_depth"),
                size: wgpu::Extent3d::default(),
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: DEPTH_FORMAT,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            })
            .create_view(&Default::default());
        Self {
            empty,
            // WebGL depth textures need a nearest sampler. The default GL filter is linear.
            sampler: (!full).then(|| device.create_sampler(&wgpu::SamplerDescriptor::default())),
        }
    }

    /// The depth and sampler entries of group 3 for `depth`.
    pub(crate) fn bindings<'a>(&'a self, depth: &'a wgpu::TextureView) -> DepthBindings<'a> {
        DepthBindings {
            depth,
            sampler: self.sampler.as_ref(),
        }
    }
}

pub(crate) struct DepthBindings<'a> {
    depth: &'a wgpu::TextureView,
    sampler: Option<&'a wgpu::Sampler>,
}

pub(crate) fn draw_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    buffer: &wgpu::Buffer,
    depth: DepthBindings<'_>,
) -> wgpu::BindGroup {
    let mut entries = vec![
        wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer,
                offset: 0,
                size: Some(uniform_size()),
            }),
        },
        wgpu::BindGroupEntry {
            binding: 1,
            resource: wgpu::BindingResource::TextureView(depth.depth),
        },
    ];
    if let Some(sampler) = depth.sampler {
        entries.push(wgpu::BindGroupEntry {
            binding: 2,
            resource: wgpu::BindingResource::Sampler(sampler),
        });
    }
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("phi_particle_draw"),
        layout,
        entries: &entries,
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
