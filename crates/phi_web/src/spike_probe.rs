//! SPIKE (renderer choice spike, never merged): size probes. Each exported function uses one
//! library, so that the wasm build keeps its code and the size difference is its cost.

#[cfg(feature = "probe_naga_oil")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn spike_probe_naga_oil(shared: &str, main: &str) -> bool {
    use naga_oil::compose::{
        ComposableModuleDescriptor, Composer, NagaModuleDescriptor, ShaderLanguage, ShaderType,
    };
    let mut composer = Composer::default();
    if composer
        .add_composable_module(ComposableModuleDescriptor {
            source: shared,
            file_path: "shared.wgsl",
            language: ShaderLanguage::Wgsl,
            as_name: Some("shared".to_owned()),
            ..Default::default()
        })
        .is_err()
    {
        return false;
    }
    composer
        .make_naga_module(NagaModuleDescriptor {
            source: main,
            file_path: "main.wgsl",
            shader_type: ShaderType::Wgsl,
            ..Default::default()
        })
        .map(|module| std::hint::black_box(module).functions.len() > 0)
        .unwrap_or(false)
}

#[cfg(feature = "probe_vello_cpu")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn spike_probe_vello_cpu(width: u16, height: u16) -> Vec<u8> {
    use vello_cpu::kurbo::{BezPath, Circle, Rect, Shape};
    use vello_cpu::{color::palette::css, Pixmap, RenderContext, Resources};
    let mut context = RenderContext::new(width, height);
    let mut resources = Resources::new();
    context.set_paint(css::ORANGE);
    context.fill_rect(&Rect::new(10.0, 10.0, 200.0, 40.0));
    context.set_paint(css::DARK_CYAN);
    let circle: BezPath = Circle::new((120.0, 120.0), 50.0).to_path(0.1);
    context.fill_path(&circle);
    context.stroke_path(&circle);
    let mut target = Pixmap::new(width, height);
    context.flush();
    context.render(&mut target, &mut resources);
    target.data_as_u8_slice().to_vec()
}

#[cfg(feature = "probe_vello")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub async fn spike_probe_vello(width: u32, height: u32) -> bool {
    use vello::kurbo::{Affine, Circle};
    use vello::peniko::{Color, Fill};
    let instance = wgpu::Instance::default();
    let Some(adapter) = instance
        .request_adapter(&wgpu::RequestAdapterOptions::default())
        .await
    else {
        return false;
    };
    let Ok((device, queue)) = adapter
        .request_device(&wgpu::DeviceDescriptor::default(), None)
        .await
    else {
        return false;
    };
    let Ok(mut renderer) = vello::Renderer::new(
        &device,
        vello::RendererOptions {
            surface_format: None,
            use_cpu: false,
            antialiasing_support: vello::AaSupport::area_only(),
            num_init_threads: None,
        },
    ) else {
        return false;
    };
    let mut scene = vello::Scene::new();
    scene.fill(
        Fill::NonZero,
        Affine::IDENTITY,
        Color::from_rgb8(255, 140, 0),
        None,
        &Circle::new((100.0, 100.0), 50.0),
    );
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    renderer
        .render_to_texture(
            &device,
            &queue,
            &scene,
            &view,
            &vello::RenderParams {
                base_color: Color::BLACK,
                width,
                height,
                antialiasing_method: vello::AaConfig::Area,
            },
        )
        .is_ok()
}
