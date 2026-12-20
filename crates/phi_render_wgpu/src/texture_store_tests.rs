use std::time::Duration;

use image::{codecs::png::PngEncoder, ExtendedColorType, ImageEncoder};
use phi_asset::{AssetPath, AssetServer, Handle, MemoryReader};
use phi_core::{App, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_cpu::CpuRenderer;
use phi_scene::{Image, ScenePlugin};

use super::HeadlessRenderer;
use crate::{readback::Readback, ImageColorSpace};

const PATH: &str = "assets/images/grid.png";

fn png(pixels: &[u8], width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    PngEncoder::new(&mut bytes)
        .write_image(pixels, width, height, ExtendedColorType::Rgba8)
        .unwrap();
    bytes
}

fn image_world(pixels: &[u8], width: u32, height: u32) -> (App, MemoryReader, Handle<Image>) {
    let reader = MemoryReader::default();
    reader.insert(PATH, png(pixels, width, height)).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader.clone()))
        .add_plugin(ScenePlugin);
    let store = app.world.get_resource_mut::<AssetServer>().unwrap();
    let handle = store.load::<Image>(PATH).unwrap();
    store
        .wait_ready(&[AssetPath::new(PATH).unwrap()], Duration::from_secs(2))
        .unwrap();
    (app, reader, handle)
}

fn image_frame(pixels: &[u8]) -> (FrameDesc, Handle<Image>) {
    let (app, _, handle) = image_world(pixels, 2, 2);
    (FrameDesc::extract(&app.world), handle)
}

fn upload(
    renderer: &mut HeadlessRenderer,
    frame: &FrameDesc,
    handle: Handle<Image>,
    color: ImageColorSpace,
) -> wgpu::Texture {
    renderer
        .pipeline
        .textures_mut()
        .upload(
            &renderer.device,
            &renderer.queue,
            &frame.assets.images,
            handle,
            color,
        )
        .unwrap()
        .unwrap()
        .texture
        .clone()
}

fn read_texture(renderer: &HeadlessRenderer, texture: &wgpu::Texture) -> Vec<u8> {
    let mut encoder = renderer.device.create_command_encoder(&Default::default());
    let readback = Readback::copy(&renderer.device, &mut encoder, texture);
    renderer.queue.submit([encoder.finish()]);
    let (tx, rx) = std::sync::mpsc::channel();
    readback.read(move |pixels| tx.send(pixels).unwrap());
    renderer.finish_readback(rx).unwrap()
}

#[test]
fn full_and_standard_upload_images_and_release_cpu_mips() {
    let pixels = [
        255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 8, 9, 10, 255,
    ];
    let (frame, handle) = image_frame(&pixels);
    let image = frame.assets.images.get(handle).unwrap();
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(16, 16, Some(level)).unwrap();
        renderer.render_to_rgba8(&frame, None).unwrap();
        assert!(renderer
            .pipeline
            .textures()
            .get(handle, ImageColorSpace::Srgb)
            .is_none());
        assert!(renderer
            .pipeline
            .textures()
            .get(handle, ImageColorSpace::Linear)
            .is_none());
        let linear = upload(&mut renderer, &frame, handle, ImageColorSpace::Linear);
        assert_eq!(linear.format(), wgpu::TextureFormat::Rgba8Unorm);
        assert_eq!(read_texture(&renderer, &linear), pixels);
        assert!(renderer
            .pipeline
            .textures()
            .get(handle, ImageColorSpace::Srgb)
            .is_none());
        assert!(!image.has_cpu_pixels());
        let texture = upload(&mut renderer, &frame, handle, ImageColorSpace::Srgb);
        assert_eq!(texture.format(), wgpu::TextureFormat::Rgba8UnormSrgb);
        assert_eq!(texture.mip_level_count(), 2);
        assert_eq!(read_texture(&renderer, &texture), pixels);
        assert!(!image.has_cpu_pixels());
    }
}

#[test]
fn basic_keeps_decoded_image_data() {
    let (frame, handle) = image_frame(&[255; 16]);
    let mut renderer = CpuRenderer::new(16, 16).unwrap();
    renderer.render(&frame, None).unwrap();
    assert!(frame.assets.images.get(handle).unwrap().has_cpu_pixels());
    assert!(FrameDesc::extract(&World::new())
        .assets
        .images
        .iter()
        .next()
        .is_none());
}

#[test]
fn a_reload_replaces_both_gpu_color_spaces_without_changing_the_handle() {
    let first_pixels = [23; 16];
    let next_pixels = [47; 16];
    let (mut app, reader, handle) = image_world(&first_pixels, 2, 2);
    let first = FrameDesc::extract(&app.world);
    let mut renderer =
        HeadlessRenderer::new_with_level(16, 16, Some(RenderLevel::Standard)).unwrap();
    let old_srgb = upload(&mut renderer, &first, handle, ImageColorSpace::Srgb);
    let old_linear = upload(&mut renderer, &first, handle, ImageColorSpace::Linear);
    renderer.render_to_rgba8(&first, None).unwrap();
    assert_eq!(
        upload(&mut renderer, &first, handle, ImageColorSpace::Srgb),
        old_srgb
    );
    assert_eq!(
        upload(&mut renderer, &first, handle, ImageColorSpace::Linear),
        old_linear
    );

    reader.insert(PATH, png(&next_pixels, 2, 2)).unwrap();
    let path = AssetPath::new(PATH).unwrap();
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    server.reload(path.file());
    server.wait_ready(&[path], Duration::from_secs(2)).unwrap();
    let next = FrameDesc::extract(&app.world);
    renderer.render_to_rgba8(&next, None).unwrap();
    assert!(renderer
        .pipeline
        .textures()
        .get(handle, ImageColorSpace::Srgb)
        .is_none());
    assert!(renderer
        .pipeline
        .textures()
        .get(handle, ImageColorSpace::Linear)
        .is_none());
    let next_srgb = upload(&mut renderer, &next, handle, ImageColorSpace::Srgb);
    let next_linear = upload(&mut renderer, &next, handle, ImageColorSpace::Linear);
    assert_ne!(next_srgb, old_srgb);
    assert_ne!(next_linear, old_linear);
    assert_eq!(read_texture(&renderer, &next_srgb), next_pixels);
    assert_eq!(read_texture(&renderer, &next_linear), next_pixels);
}

#[test]
fn the_texture_store_uploads_only_mips_that_fit_the_requested_device_limits() {
    let (app, _, handle) = image_world(&[37; 64], 4, 4);
    let images = app
        .world
        .get_resource::<AssetServer>()
        .unwrap()
        .assets::<Image>();
    let adapter = crate::gpu::headless_adapter(wgpu::Backends::PRIMARY).unwrap();
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        required_limits: wgpu::Limits {
            max_texture_dimension_2d: 2,
            ..wgpu::Limits::downlevel_defaults()
        },
        ..Default::default()
    }))
    .unwrap();
    let mut store = crate::TextureStore::default();
    let texture = &store
        .upload(&device, &queue, &images, handle, ImageColorSpace::Srgb)
        .unwrap()
        .unwrap()
        .texture;
    assert_eq!((texture.width(), texture.height()), (2, 2));
    assert_eq!(texture.mip_level_count(), 2);
    let mut encoder = device.create_command_encoder(&Default::default());
    let readback = Readback::copy(&device, &mut encoder, texture);
    queue.submit([encoder.finish()]);
    let (tx, rx) = std::sync::mpsc::channel();
    readback.read(move |pixels| tx.send(pixels).unwrap());
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    assert_eq!(rx.recv().unwrap().unwrap(), [37; 16]);
}

#[test]
fn one_packed_image_in_the_metal_rough_and_occlusion_slots_uploads_one_time() {
    use phi_core::Mat4;
    use phi_render::MeshInstanceDesc;
    use phi_scene::{Material3D, MeshShape3D, MeshSource3D, TextureLink};

    let (mut frame, handle) = image_frame(&[200; 16]);
    frame.meshes.push(MeshInstanceDesc {
        entity: None,
        mesh: MeshSource3D::Shape(MeshShape3D::Cube),
        transform: Mat4::IDENTITY,
        material: Material3D {
            metallic_roughness_texture: Some(TextureLink::Image(handle)),
            occlusion_texture: Some(TextureLink::Image(handle)),
            ..Material3D::default()
        },
        not_shadow_caster: false,
        not_shadow_receiver: false,
        skin: None,
        layer_bit: 1,
    });
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(16, 16, Some(level)).unwrap();
        renderer.render_to_rgba8(&frame, None).unwrap();
        let textures = renderer.pipeline.textures();
        assert_eq!(textures.len(), 1, "{level:?}");
        assert!(
            textures.get(handle, ImageColorSpace::Linear).is_some(),
            "{level:?}"
        );
    }
}
