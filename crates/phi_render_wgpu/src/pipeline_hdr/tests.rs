use super::*;
use phi_render::FrameDesc;

#[test]
fn the_postprocess_uniform_size_is_supported_by_webgl2() {
    assert!(
        std::mem::size_of::<PostProcessUniform>().is_multiple_of(16),
        "WebGL2 requires a uniform buffer size divisible by 16"
    );
}

#[test]
fn standard_draws_directly_to_a_window_with_a_small_side() {
    let adapter =
        crate::gpu::headless_adapter(wgpu::Backends::PRIMARY).expect("a headless GPU adapter");
    let caps = crate::RenderCaps::from_adapter(adapter, Some(RenderLevel::Standard))
        .expect("Standard capabilities");
    let (device, queue) = pollster::block_on(
        adapter.request_device(&crate::gpu::device_descriptor("small_forward_test", &caps)),
    )
    .expect("headless GPU device");
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let msaa = caps.with_output_format(adapter, format).msaa4_available;
    let mut pipeline =
        HdrPipeline::new_with_level(&device, &queue, format, 1, 3, RenderLevel::Standard, msaa)
            .expect("a GPU pipeline");
    let mut frame = FrameDesc::extract(&phi_core::World::new());
    frame.post.bloom_enabled = false;
    for (width, height) in [(1, 3), (3, 2)] {
        let output = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("small window output"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        pipeline.resize(&device, width, height);
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        pipeline
            .render(
                &device,
                &queue,
                &frame,
                None,
                &output.create_view(&Default::default()),
            )
            .unwrap();
        let error = pollster::block_on(scope.pop());
        assert!(
            error.is_none(),
            "invalid direct render at {width} by {height}: {error:?}"
        );
    }
}

#[test]
fn the_public_pipeline_keeps_a_filterable_scene_with_a_float_output() {
    let adapter =
        crate::gpu::headless_adapter(wgpu::Backends::PRIMARY).expect("a headless GPU adapter");
    let caps = crate::RenderCaps::from_adapter(adapter, Some(RenderLevel::Standard))
        .expect("Standard capabilities");
    let mut desc = crate::gpu::device_descriptor("float_output_test", &caps);
    let format = if adapter
        .features()
        .contains(wgpu::Features::FLOAT32_BLENDABLE)
    {
        desc.required_features = wgpu::Features::FLOAT32_BLENDABLE;
        wgpu::TextureFormat::Rgba32Float
    } else {
        wgpu::TextureFormat::Rgba16Float
    };
    let (device, queue) =
        pollster::block_on(adapter.request_device(&desc)).expect("headless GPU device");
    let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let mut pipeline = HdrPipeline::new(&device, &queue, format, 16, 16);
    let output = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("float output"),
        size: wgpu::Extent3d {
            width: 16,
            height: 16,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let mut frame = FrameDesc::extract(&phi_core::World::new());
    frame.post.bloom_enabled = false;
    pipeline
        .render(
            &device,
            &queue,
            &frame,
            None,
            &output.create_view(&Default::default()),
        )
        .unwrap();
    let error = pollster::block_on(scope.pop());
    assert!(
        error.is_none(),
        "a float output must not require float scene filtering: {error:?}"
    );
    assert_eq!(
        pipeline.attachments.samples,
        Msaa::Off,
        "a public pipeline without adapter capabilities must not assume four samples"
    );
    assert_eq!(pipeline.output_format(), format);
    assert_eq!(
        pipeline.targets._scene_texture.format(),
        wgpu::TextureFormat::Rgba8UnormSrgb,
        "the Standard intermediate remains eight-bit"
    );
}

#[test]
fn standard_uses_an_eight_bit_scene_and_smaller_bloom_targets() {
    let adapter =
        crate::gpu::headless_adapter(wgpu::Backends::PRIMARY).expect("a headless GPU adapter");
    let caps = crate::RenderCaps::from_adapter(adapter, Some(RenderLevel::Full))
        .expect("Full capabilities");
    assert_eq!(caps.level, RenderLevel::Full);
    let (device, queue) = pollster::block_on(
        adapter.request_device(&crate::gpu::device_descriptor("forward_path_test", &caps)),
    )
    .expect("headless GPU device");
    let pipeline = |level| {
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let caps = crate::RenderCaps::from_adapter(adapter, Some(level))
            .expect("capabilities")
            .with_output_format(adapter, format);
        HdrPipeline::new_with_level(
            &device,
            &queue,
            format,
            160,
            100,
            level,
            caps.msaa4_available,
        )
        .expect("a GPU pipeline")
    };
    let full = pipeline(RenderLevel::Full);
    let standard = pipeline(RenderLevel::Standard);
    let full_mip = &full.targets.bloom_mips[0]._texture;
    let standard_mip = &standard.targets.bloom_mips[0]._texture;
    assert_eq!(
        (standard_mip.width(), standard_mip.height()),
        (full_mip.width() / 2, full_mip.height() / 2),
        "Standard bloom starts at half the dimensions of Full"
    );
    assert!(standard.targets.bloom_mips.len() < full.targets.bloom_mips.len());
    for mip in &standard.targets.bloom_mips {
        assert_eq!(mip._texture.format(), wgpu::TextureFormat::Rgba8Unorm);
    }
    for mip in &full.targets.bloom_mips {
        assert_eq!(mip._texture.format(), HDR_FORMAT);
    }
    assert_eq!(
        standard.targets._scene_texture.format(),
        wgpu::TextureFormat::Rgba8UnormSrgb,
        "Standard keeps the scene in an 8-bit target"
    );
    assert_eq!(full.targets._scene_texture.format(), HDR_FORMAT);
}

#[test]
fn a_pipeline_without_four_sample_support_uses_one_sample() {
    let adapter =
        crate::gpu::headless_adapter(wgpu::Backends::PRIMARY).expect("a headless GPU adapter");
    let caps = crate::RenderCaps::from_adapter(adapter, Some(RenderLevel::Standard))
        .expect("Standard capabilities");
    let (device, queue) = pollster::block_on(
        adapter.request_device(&crate::gpu::device_descriptor("sample_fallback", &caps)),
    )
    .expect("headless GPU device");
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let mut pipeline = HdrPipeline::new_with_level(
        &device,
        &queue,
        format,
        16,
        16,
        RenderLevel::Standard,
        false,
    )
    .unwrap();
    let output = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("fallback output"),
        size: wgpu::Extent3d {
            width: 16,
            height: 16,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let frame = FrameDesc::extract(&phi_core::World::new());
    assert_eq!(frame.graphics.msaa, Msaa::X4);
    pipeline
        .render(
            &device,
            &queue,
            &frame,
            None,
            &output.create_view(&Default::default()),
        )
        .unwrap();
    assert_eq!(pipeline.attachments.samples, Msaa::Off);
    assert!(pipeline.fxaa.input().is_some());
    assert!(pollster::block_on(scope.pop()).is_none());
}

#[test]
fn standard_texture_views_use_rgba_even_when_the_window_is_bgra() {
    use phi_core::{Transform3D, Vec3, World};
    use phi_scene::{
        Material3D, Mesh3D, MeshShape3D, RenderTextureSize, RenderTextures, TextureCamera3D,
    };

    let adapter = crate::gpu::headless_adapter(wgpu::Backends::PRIMARY).unwrap();
    let caps = crate::RenderCaps::from_adapter(adapter, Some(RenderLevel::Standard)).unwrap();
    let (device, queue) = pollster::block_on(
        adapter.request_device(&crate::gpu::device_descriptor("texture_view_bgra", &caps)),
    )
    .unwrap();
    let format = wgpu::TextureFormat::Bgra8UnormSrgb;
    let msaa = caps.with_output_format(adapter, format).msaa4_available;
    let mut pipeline =
        HdrPipeline::new_with_level(&device, &queue, format, 64, 64, RenderLevel::Standard, msaa)
            .unwrap();
    let mut world = World::new();
    let textures =
        RenderTextures::new([("view".to_owned(), RenderTextureSize::Pixels(32, 32))].into())
            .unwrap();
    let target = textures.get("view").unwrap().0;
    world.insert_resource(textures);
    let camera = world.spawn();
    world.insert_component(
        camera,
        Transform3D {
            position: Vec3::Z * 4.0,
            ..Default::default()
        },
    );
    world.insert_component(camera, TextureCamera3D::new(target));
    let cube = world.spawn();
    world.insert_component(cube, Transform3D::default());
    world.insert_component(cube, Mesh3D::new(MeshShape3D::Cube, Material3D::default()));
    let frame = FrameDesc::extract(&world);
    let output = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("bgra window output"),
        size: wgpu::Extent3d {
            width: 64,
            height: 64,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    pipeline
        .render(
            &device,
            &queue,
            &frame,
            None,
            &output.create_view(&Default::default()),
        )
        .unwrap();
    assert_eq!(
        pipeline.render_texture(target).unwrap().format(),
        wgpu::TextureFormat::Rgba8UnormSrgb
    );
    assert!(pollster::block_on(scope.pop()).is_none());
}

#[test]
fn a_sky_only_view_releases_its_buffers_when_the_camera_stops() {
    use phi_core::{Transform3D, World};
    use phi_scene::{RenderTextureSize, RenderTextures, TextureCamera3D};

    let adapter = crate::gpu::headless_adapter(wgpu::Backends::PRIMARY).unwrap();
    let caps = crate::RenderCaps::from_adapter(adapter, Some(RenderLevel::Standard)).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(
        &crate::gpu::device_descriptor("texture_view_lifecycle", &caps),
    ))
    .unwrap();
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let msaa = caps.with_output_format(adapter, format).msaa4_available;
    let mut pipeline =
        HdrPipeline::new_with_level(&device, &queue, format, 64, 64, RenderLevel::Standard, msaa)
            .unwrap();
    let output = device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("texture camera lifecycle output"),
            size: wgpu::Extent3d {
                width: 64,
                height: 64,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        })
        .create_view(&Default::default());
    let mut world = World::new();
    let textures =
        RenderTextures::new([("sky".to_owned(), RenderTextureSize::Pixels(32, 32))].into())
            .unwrap();
    let target = textures.get("sky").unwrap().0;
    world.insert_resource(textures);
    let camera = world.spawn();
    world.insert_component(camera, Transform3D::default());
    world.insert_component(camera, TextureCamera3D::new(target));
    pipeline
        .render(&device, &queue, &FrameDesc::extract(&world), None, &output)
        .unwrap();
    assert_eq!(pipeline.pass_3d.texture_view_count(), 1);

    world
        .get_component_mut::<TextureCamera3D>(camera)
        .unwrap()
        .active = false;
    pipeline
        .render(&device, &queue, &FrameDesc::extract(&world), None, &output)
        .unwrap();
    assert_eq!(pipeline.pass_3d.texture_view_count(), 0);
    assert!(pipeline.render_texture(target).is_ok());
}
