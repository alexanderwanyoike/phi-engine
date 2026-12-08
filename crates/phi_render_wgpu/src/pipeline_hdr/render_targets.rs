use wgpu::util::DeviceExt;

use super::{
    BloomMip, BloomParams, HdrPipeline, RenderTargets, SceneTargetConfig, BLOOM_FILTER_RADIUS,
    DEPTH_FORMAT, HDR_BLOOM_SUM_LIMIT,
};

impl HdrPipeline {
    pub(super) fn create_targets(
        device: &wgpu::Device,
        sampler: &wgpu::Sampler,
        bloom_bgl: &wgpu::BindGroupLayout,
        post_bgl: &wgpu::BindGroupLayout,
        pp_buf: &wgpu::Buffer,
        size: (u32, u32),
        config: SceneTargetConfig,
    ) -> RenderTargets {
        let (width, height) = size;
        let make_color_tex = |label: &str, w: u32, h: u32, format| {
            let tex = device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d {
                    width: w.max(1),
                    height: h.max(1),
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                    | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
            (tex, view)
        };

        let (scene_texture, scene_view) = make_color_tex("phi_scene", width, height, config.format);

        let depth_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("phi_depth_3d"),
            size: wgpu::Extent3d {
                width: width.max(1),
                height: height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        let depth_view = depth_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let (bloom_divisor, mip_count) = config.bloom_levels();
        let mut bloom_mips = Vec::with_capacity(mip_count);
        let mut mw = (width / bloom_divisor).max(1);
        let mut mh = (height / bloom_divisor).max(1);
        for i in 0..mip_count {
            let (tex, view) =
                make_color_tex(&format!("phi_bloom_mip_{i}"), mw, mh, config.bloom_format());
            bloom_mips.push(BloomMip {
                _texture: tex,
                view,
                width: mw,
                height: mh,
            });
            mw = (mw / 2).max(1);
            mh = (mh / 2).max(1);
        }

        let make_bloom_step =
            |label: &str, src_view: &wgpu::TextureView, src_w: u32, src_h: u32| {
                let buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some(label),
                    contents: bytemuck::bytes_of(&BloomParams {
                        texel_size: [1.0 / src_w.max(1) as f32, 1.0 / src_h.max(1) as f32],
                        threshold: 0.85,
                        knee: 0.35,
                        filter_radius: BLOOM_FILTER_RADIUS,
                        exposure: 1.0,
                        max_input: HDR_BLOOM_SUM_LIMIT / mip_count as f32,
                        _pad: 0.0,
                    }),
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                });
                let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some(label),
                    layout: bloom_bgl,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: wgpu::BindingResource::TextureView(src_view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::Sampler(sampler),
                        },
                        wgpu::BindGroupEntry {
                            binding: 2,
                            resource: buf.as_entire_binding(),
                        },
                    ],
                });
                (bg, buf)
            };

        let (prefilter_bg, prefilter_buf) =
            make_bloom_step("phi_prefilter", &scene_view, width, height);

        let mut downsample_bgs = Vec::with_capacity(mip_count - 1);
        for i in 1..mip_count {
            let src = &bloom_mips[i - 1];
            downsample_bgs.push(make_bloom_step(
                &format!("phi_down_{i}"),
                &src.view,
                src.width,
                src.height,
            ));
        }

        let mut upsample_bgs = Vec::with_capacity(mip_count - 1);
        for i in (1..mip_count).rev() {
            let src = &bloom_mips[i];
            upsample_bgs.push(make_bloom_step(
                &format!("phi_up_{i}"),
                &src.view,
                src.width,
                src.height,
            ));
        }

        let post_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("phi_post_bg"),
            layout: post_bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&scene_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&bloom_mips[0].view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: pp_buf.as_entire_binding(),
                },
            ],
        });

        RenderTargets {
            width,
            height,
            _scene_texture: scene_texture,
            scene_view,
            _depth_texture: depth_texture,
            depth_view,
            bloom_mips,
            prefilter_bg,
            prefilter_buf,
            downsample_bgs,
            upsample_bgs,
            post_bg,
        }
    }
}
