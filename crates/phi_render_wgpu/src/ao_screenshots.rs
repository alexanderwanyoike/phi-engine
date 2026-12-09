use super::{compare, screenshot_gpu, CpuRenderer, HeadlessRenderer, HEIGHT, WIDTH};
use phi_render::{AmbientOcclusion, Msaa, RenderLevel};

#[path = "../tests/support/ao_scene.rs"]
mod ao_scene;

#[test]
fn corner_references_for_each_level_and_ao_quality() {
    let mut frame = ao_scene::frame();
    frame.graphics.msaa = Msaa::Off;
    let mut failures = Vec::new();
    let mut basic = CpuRenderer::new(WIDTH, HEIGHT).unwrap();
    for (quality, name) in [
        (AmbientOcclusion::Off, "ao-off"),
        (AmbientOcclusion::High, "ao-high"),
    ] {
        frame.graphics.ambient_occlusion = quality;
        basic.render(&frame, None).unwrap();
        compare("basic", name, basic.rgba().to_vec(), &mut failures);
    }
    if let Some(gpu) = screenshot_gpu() {
        for (level_name, level) in [
            ("full", RenderLevel::Full),
            ("standard", RenderLevel::Standard),
        ] {
            let mut renderer =
                HeadlessRenderer::new_with_adapter(WIDTH, HEIGHT, Some(level), &gpu).unwrap();
            let ao_available = renderer.caps().limits.max_storage_textures_per_shader_stage >= 5
                && level == RenderLevel::Full;
            let qualities = [
                (AmbientOcclusion::Off, "ao-off"),
                (AmbientOcclusion::Low, "ao-low"),
                (AmbientOcclusion::Medium, "ao-medium"),
                (AmbientOcclusion::High, "ao-high"),
                (AmbientOcclusion::Ultra, "ao-ultra"),
            ];
            for (quality, name) in qualities {
                if level == RenderLevel::Standard
                    && !matches!(quality, AmbientOcclusion::Off | AmbientOcclusion::High)
                {
                    continue;
                }
                frame.graphics.ambient_occlusion = quality;
                for fxaa in [false, true] {
                    if !fxaa && !renderer.caps().msaa4_available {
                        continue;
                    }
                    frame.graphics.fxaa = fxaa;
                    let image = renderer.render_to_rgba8(&frame, None).unwrap();
                    let name = if level == RenderLevel::Full && !ao_available {
                        "ao-off"
                    } else {
                        name
                    };
                    let reference = if fxaa {
                        format!("{name}-fxaa")
                    } else {
                        name.to_owned()
                    };
                    compare(level_name, &reference, image, &mut failures);
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_device_with_four_storage_textures_still_draws_full_without_ao() {
    use crate::{pipeline_hdr::HdrPipeline, readback::Readback, RenderCaps};
    let Some(gpu) = screenshot_gpu() else {
        return;
    };
    let adapter = &gpu.adapter;
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut caps = RenderCaps::from_adapter(adapter, Some(RenderLevel::Full))
        .unwrap()
        .with_output_format(adapter, format);
    caps.limits.max_storage_textures_per_shader_stage =
        caps.limits.max_storage_textures_per_shader_stage.min(4);
    assert!(!caps.frame_stats().ambient_occlusion_available);
    let (device, queue) = pollster::block_on(
        adapter.request_device(&crate::gpu::device_descriptor("four-storage-test", &caps)),
    )
    .unwrap();
    let mut pipeline = HdrPipeline::new_with_level(
        &device,
        &queue,
        format,
        WIDTH,
        HEIGHT,
        RenderLevel::Full,
        caps.msaa4_available,
    )
    .unwrap();
    let output = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: WIDTH,
            height: HEIGHT,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = output.create_view(&Default::default());
    let mut frame = ao_scene::frame();
    let mut render = |quality| {
        frame.graphics.ambient_occlusion = quality;
        pipeline
            .render(&device, &queue, &frame, None, &view)
            .unwrap();
        let mut encoder = device.create_command_encoder(&Default::default());
        let read = Readback::copy(&device, &mut encoder, &output);
        queue.submit([encoder.finish()]);
        let (tx, rx) = std::sync::mpsc::channel();
        read.read(move |pixels| tx.send(pixels).unwrap());
        gpu.poll_wait();
        rx.recv().unwrap().unwrap()
    };
    let high = render(AmbientOcclusion::High);
    assert_eq!(high, render(AmbientOcclusion::Off));
    assert!(high.as_chunks::<4>().0.iter().any(|p| p[0] > 100));
}
