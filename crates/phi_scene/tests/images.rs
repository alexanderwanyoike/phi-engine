use std::time::Duration;

use image::{codecs::png::PngEncoder, ExtendedColorType, ImageEncoder};
use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_scene::{Image, ImageLoader};

const PNG_PATH: &str = "assets/images/grid.png";

fn png(pixels: &[u8], width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    PngEncoder::new(&mut bytes)
        .write_image(pixels, width, height, ExtendedColorType::Rgba8)
        .unwrap();
    bytes
}

#[test]
fn a_png_loads_its_rgba_pixels_and_box_filtered_mips() {
    let pixels: Vec<u8> = (0..16)
        .flat_map(|i| [i * 4, i * 4 + 1, i * 4 + 2, 255])
        .collect();
    let reader = MemoryReader::default();
    reader.insert(PNG_PATH, png(&pixels, 4, 4)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(ImageLoader);
    let handle = server.load::<Image>(PNG_PATH).unwrap();
    server
        .wait_ready(&[AssetPath::new(PNG_PATH).unwrap()], Duration::from_secs(2))
        .unwrap();

    let assets = server.assets::<Image>();
    let image = assets.get(handle).unwrap();
    assert_eq!((image.width(), image.height()), (4, 4));
    let mips = image.mips().unwrap();
    assert_eq!(mips[0], pixels);
    assert_eq!(
        mips[1],
        [10, 11, 12, 255, 18, 19, 20, 255, 42, 43, 44, 255, 50, 51, 52, 255]
    );
    assert_eq!(mips[2], [30, 31, 32, 255]);
}

#[test]
fn releases_decoded_pixels_and_restores_them_for_a_late_renderer() {
    use image::ImageFormat;
    let pixels = vec![9, 11, 12, 255, 23, 65, 12, 255];
    let bytes = png(&pixels, 1, 2);
    let loaded = Image::decode(&bytes, ImageFormat::Png).unwrap();
    let first = loaded.mips().unwrap();
    assert_eq!(first[1], [16, 38, 12, 255]);
    assert!(loaded.has_cpu_pixels());
    loaded.release_cpu_pixels();
    assert!(!loaded.has_cpu_pixels());
    let restored = loaded.mips().unwrap();
    assert_eq!(restored[0], pixels);
    assert_eq!(restored[1], first[1]);
    assert!(!std::sync::Arc::ptr_eq(&first, &restored));
}

#[test]
fn a_jpeg_decodes_to_rgba_with_opaque_alpha() {
    use image::{codecs::jpeg::JpegEncoder, ImageFormat};
    let mut bytes = Vec::new();
    JpegEncoder::new_with_quality(&mut bytes, 100)
        .write_image(&[91, 91, 91, 91, 91, 91], 2, 1, ExtendedColorType::Rgb8)
        .unwrap();
    let image = Image::decode(&bytes, ImageFormat::Jpeg).unwrap();
    assert_eq!((image.width(), image.height()), (2, 1));
    let mips = image.mips().unwrap();
    assert_eq!(mips[0], vec![91, 91, 91, 255, 91, 91, 91, 255]);
}

#[test]
fn invalid_image_bytes_report_the_path() {
    use phi_asset::{AssetError, LoadState};
    use phi_core::App;
    use phi_scene::ScenePlugin;
    let reader = MemoryReader::default();
    reader.insert(PNG_PATH, vec![1, 2, 3]).unwrap();
    let mut app = App::new();
    app.insert_resource(AssetServer::new(reader))
        .add_plugin(ScenePlugin);
    let server = app.world.get_resource_mut::<AssetServer>().unwrap();
    let handle = server.load::<Image>(PNG_PATH).unwrap();
    assert!(server
        .wait_ready(&[AssetPath::new(PNG_PATH).unwrap()], Duration::from_secs(2))
        .is_err());
    assert!(matches!(
        server.handle_state(handle),
        Some(LoadState::Failed(AssetError::Parse { path, .. })) if path == PNG_PATH
    ));
}
