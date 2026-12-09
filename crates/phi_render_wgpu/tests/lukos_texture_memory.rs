use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_render_wgpu::{ImageColorSpace, TextureStore};
use phi_scene::{Image, ImageLoader};

#[test]
#[ignore = "requires the local Lukos Path 2 art files"]
fn measures_lukos_model_texture_gpu_memory() {
    let inputs = [
        ("PHI_LUKOS_BASE_COLOUR", "base.png", ImageColorSpace::Srgb),
        (
            "PHI_LUKOS_METALLIC_ROUGHNESS",
            "packed.png",
            ImageColorSpace::Linear,
        ),
        ("PHI_LUKOS_NORMAL", "normal.png", ImageColorSpace::Linear),
    ];
    let reader = MemoryReader::default();
    for (variable, name, _) in inputs {
        let source = std::env::var_os(variable).expect("give the path to the PNG art file");
        reader
            .insert(
                &format!("assets/images/{name}"),
                std::fs::read(source).unwrap(),
            )
            .unwrap();
    }
    let mut server = AssetServer::new(reader);
    server.add_loader(ImageLoader);
    let handles = inputs.map(|(_, name, _)| {
        server
            .load::<Image>(&format!("assets/images/{name}"))
            .unwrap()
    });
    server.poll();
    let images = server.assets::<Image>();

    let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
    descriptor.backends = wgpu::Backends::VULKAN;
    let instance = wgpu::Instance::new(descriptor);
    let adapter =
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
            .unwrap();
    let (device, queue) =
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).unwrap();
    let before = device.get_internal_counters().hal.texture_memory.read();
    let mut store = TextureStore::default();
    let mut rgba_bytes = 0;
    for ((_, name, colour), handle) in inputs.into_iter().zip(handles) {
        assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
        let image = images.get(handle).unwrap();
        let bytes: usize = image.mips().unwrap().iter().map(Vec::len).sum();
        rgba_bytes += bytes;
        println!(
            "{name}: {} x {}, {bytes} mip bytes",
            image.width(),
            image.height()
        );
        let texture = store
            .upload(&device, &queue, &images, handle, colour)
            .unwrap()
            .unwrap();
        assert_eq!(texture.texture.size().width, image.width());
        assert_eq!(texture.texture.size().height, image.height());
        assert!(!image.has_cpu_pixels());
    }
    queue.submit([]);
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    let allocated = device.get_internal_counters().hal.texture_memory.read() - before;
    let info = adapter.get_info();
    println!(
        "{} ({:?}, {:?}): {allocated} bytes of texture memory, {rgba_bytes} RGBA mip bytes",
        info.name, info.backend, info.device_type
    );
    assert!(
        allocated > 0,
        "the Vulkan backend must report texture allocations"
    );
}
