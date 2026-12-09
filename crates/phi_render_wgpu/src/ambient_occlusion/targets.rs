use super::{AoCompute, DEPTH_FORMAT, EDGE_FORMAT, FLOAT_FORMAT, NORMAL_FORMAT};
use wgpu::{BindingResource, TextureUsages as Usage};

pub(super) struct AoTargets {
    pub(super) size: (u32, u32),
    pub(super) depth: wgpu::TextureView,
    pub(super) normals: wgpu::TextureView,
    pub(super) depth_group: wgpu::BindGroup,
    pub(super) visibility_group: wgpu::BindGroup,
    pub(super) denoise_group: wgpu::BindGroup,
    pub(super) sample_group: wgpu::BindGroup,
}

pub(super) fn texture(
    device: &wgpu::Device,
    size: (u32, u32),
    mips: u32,
    format: wgpu::TextureFormat,
    usage: Usage,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("phi_ao_target"),
        size: wgpu::Extent3d {
            width: size.0,
            height: size.1,
            depth_or_array_layers: 1,
        },
        mip_level_count: mips,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}

fn group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    resources: &[BindingResource<'_>],
) -> wgpu::BindGroup {
    let entries: Vec<_> = resources
        .iter()
        .enumerate()
        .map(|(index, resource)| wgpu::BindGroupEntry {
            binding: index as u32,
            resource: resource.clone(),
        })
        .collect();
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("phi_ao_group"),
        layout,
        entries: &entries,
    })
}

pub(super) fn sample_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    view: &wgpu::TextureView,
) -> wgpu::BindGroup {
    group(device, layout, &[BindingResource::TextureView(view)])
}

impl AoTargets {
    pub(super) fn new(
        device: &wgpu::Device,
        compute: &AoCompute,
        sample_layout: &wgpu::BindGroupLayout,
        size: (u32, u32),
    ) -> Self {
        let render = |format| {
            texture(
                device,
                size,
                1,
                format,
                Usage::RENDER_ATTACHMENT | Usage::TEXTURE_BINDING,
            )
            .create_view(&Default::default())
        };
        let storage = |format| {
            texture(
                device,
                size,
                1,
                format,
                Usage::STORAGE_BINDING | Usage::TEXTURE_BINDING,
            )
            .create_view(&Default::default())
        };
        let depth = render(DEPTH_FORMAT);
        let normals = render(NORMAL_FORMAT);
        // Each depth workgroup fills a 16x16 block, including its four lower mips.
        let padded = (size.0.div_ceil(16) * 16, size.1.div_ceil(16) * 16);
        let mips = texture(
            device,
            padded,
            5,
            FLOAT_FORMAT,
            Usage::STORAGE_BINDING | Usage::TEXTURE_BINDING,
        );
        let mip_views: Vec<_> = (0..5)
            .map(|level| {
                mips.create_view(&wgpu::TextureViewDescriptor {
                    base_mip_level: level,
                    mip_level_count: Some(1),
                    ..Default::default()
                })
            })
            .collect();
        let all_mips = mips.create_view(&Default::default());
        let noisy = storage(FLOAT_FORMAT);
        let edges = storage(EDGE_FORMAT);
        let output = storage(FLOAT_FORMAT);

        let mut depth_resources = vec![BindingResource::TextureView(&depth)];
        depth_resources.extend(mip_views.iter().map(BindingResource::TextureView));
        depth_resources.push(compute.view.as_entire_binding());
        let depth_group = group(device, &compute.depth.layout, &depth_resources);
        let visibility_group = group(
            device,
            &compute.visibility.layout,
            &[
                BindingResource::TextureView(&all_mips),
                BindingResource::TextureView(&normals),
                BindingResource::TextureView(&noisy),
                BindingResource::TextureView(&edges),
                compute.view.as_entire_binding(),
            ],
        );
        let denoise_group = group(
            device,
            &compute.denoise.layout,
            &[
                BindingResource::TextureView(&noisy),
                BindingResource::TextureView(&edges),
                BindingResource::TextureView(&output),
            ],
        );
        let sample_group = sample_group(device, sample_layout, &output);
        Self {
            size,
            depth,
            normals,
            depth_group,
            visibility_group,
            denoise_group,
            sample_group,
        }
    }
}
