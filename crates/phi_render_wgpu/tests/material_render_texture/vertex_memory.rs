use phi_render::{AmbientOcclusion, ShadowQuality};
use phi_render_wgpu::HdrPipeline;

use super::*;

#[test]
fn a_frame_without_meshes_releases_the_vertex_texture_copy() {
    const SIDE: u32 = 512;
    const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
    const SHADER: &str = r#"
import phi::material::hooks::Vertex;
@group(3) @binding(11) var paint_map: texture_2d<f32>;
fn vertex(input: Vertex) -> Vertex {
    var out = input;
    out.clip.x += textureLoad(paint_map, vec2<i32>(0), 0).r;
    return out;
}
"#;
    let (mut world, source, _, panel) = scene();
    attach_texture_parameter(&mut world, panel, SHADER);
    let mut frame = FrameDesc::extract(&world);
    frame.graphics.shadow_quality = ShadowQuality::Off;
    frame.graphics.ambient_occlusion = AmbientOcclusion::Off;
    frame.views.clear();
    frame.render_textures.retain(|target| target.id == source);
    frame.render_textures[0].size = RenderTextureSize::Pixels(SIDE, SIDE);
    let mut without_meshes = frame.clone();
    without_meshes.meshes.clear();

    let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
    descriptor.backends = wgpu::Backends::VULKAN;
    let instance = wgpu::Instance::new(descriptor);
    let adapter =
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
            .unwrap();
    let (device, queue) =
        pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).unwrap();
    let output = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: 64,
            height: 64,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let view = output.create_view(&Default::default());
    let mut pipeline = HdrPipeline::new(&device, &queue, FORMAT, 64, 64);
    let mut draw = |frame| {
        pipeline
            .render(&device, &queue, frame, None, &view)
            .unwrap();
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        device.get_internal_counters().hal.texture_memory.read()
    };

    let with_copy = draw(&frame);
    let after_scene_change = draw(&without_meshes);
    let copy_bytes = isize::try_from(SIDE * SIDE * 4).unwrap();
    assert!(
        with_copy - after_scene_change >= copy_bytes,
        "expected to release {copy_bytes} bytes, renderer released {}",
        with_copy - after_scene_change,
    );
}
