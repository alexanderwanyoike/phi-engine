use std::time::Duration;

use image::{codecs::png::PngEncoder, ExtendedColorType, ImageEncoder};
use phi_asset::{AssetPath, AssetServer, Handle, MemoryReader};
use phi_core::{App, World};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_cpu::CpuRenderer;
use phi_scene::{Image, ScenePlugin};

use super::HeadlessRenderer;
use crate::{readback::Readback, ImageColorSpace};

fn image_frame(pixels: &[u8]) -> (FrameDesc, Handle<Image>) {
    let path = "assets/images/grid.png";
    let mut png = Vec::new();
    PngEncoder::new(&mut png)
        .write_image(pixels, 2, 2, ExtendedColorType::Rgba8)
        .unwrap();
    let reader = MemoryReader::default();
    reader.insert(path, png).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin);
    let store = app.world.get_resource_mut::<AssetServer>().unwrap();
    let handle = store.load::<Image>(path).unwrap();
    store
        .wait_ready(&[AssetPath::new(path).unwrap()], Duration::from_secs(2))
        .unwrap();
    (FrameDesc::extract(&app.world), handle)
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
        let texture = &renderer
            .pipeline
            .textures()
            .get(handle, ImageColorSpace::Srgb)
            .unwrap()
            .texture;
        assert_eq!(texture.format(), wgpu::TextureFormat::Rgba8UnormSrgb);
        assert_eq!(texture.mip_level_count(), 2);
        assert_eq!(read_texture(&renderer, texture), pixels);
        assert!(!image.has_cpu_pixels());

        let linear = renderer
            .pipeline
            .textures_mut()
            .upload(
                &renderer.device,
                &renderer.queue,
                &frame.assets.images,
                handle,
                ImageColorSpace::Linear,
            )
            .unwrap()
            .unwrap()
            .texture
            .clone();
        assert_eq!(linear.format(), wgpu::TextureFormat::Rgba8Unorm);
        assert_eq!(read_texture(&renderer, &linear), pixels);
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
