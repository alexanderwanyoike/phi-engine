use std::sync::Arc;

use phi_core::World;

use crate::pipeline_hdr::HdrPipeline;
use crate::png_file::png_file;
use crate::readback::Readback;
use crate::surface_formats::SurfaceFormats;
use crate::surface_frame::surface_frame;
use crate::RenderError;

/// Interactive windowed renderer backed by `winit` + `wgpu`.
pub struct WindowedRenderer {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    formats: SurfaceFormats,
    pipeline: HdrPipeline,
}

impl WindowedRenderer {
    /// Starts the renderer when the GPU device is ready.
    ///
    /// docs/RENDERING.md (Graphics Start) gives the reason that this is a future.
    pub async fn new(window: Arc<winit::window::Window>) -> Result<Self, RenderError> {
        let size = window.inner_size();
        let width = size.width.max(1);
        let height = size.height.max(1);

        // EGL on Wayland needs the display handle when the instance starts.
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle(
            Box::new(Arc::clone(&window)),
        ));
        let surface = instance.create_surface(window)?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
                apply_limit_buckets: false,
            })
            .await
            .map_err(|_| RenderError::NoAdapter)?;
        let info = adapter.get_info();
        tracing::info!(
            adapter = %info.name,
            backend = ?info.backend,
            "Initialized Phi window wgpu renderer"
        );

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("phi_window_device"),
                required_features: wgpu::Features::empty(),
                required_limits: crate::gpu::required_limits(adapter.limits()),
                experimental_features: wgpu::ExperimentalFeatures::disabled(),
                memory_hints: wgpu::MemoryHints::Performance,
                trace: wgpu::Trace::Off,
            })
            .await?;

        let caps = surface.get_capabilities(&adapter);
        let formats =
            SurfaceFormats::choose(&caps.formats).ok_or(RenderError::UnsupportedSurface)?;

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: formats.surface,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width,
            height,
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: caps.alpha_modes[0],
            view_formats: formats.extra_view_formats(),
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let pipeline = HdrPipeline::new(&device, &queue, formats.view, width, height);
        Ok(Self {
            surface,
            device,
            queue,
            config,
            formats,
            pipeline,
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
        self.pipeline.resize(&self.device, width, height);
    }

    pub fn render(&mut self, world: &mut World) -> Result<(), RenderError> {
        let Some(frame) = surface_frame(self.surface.get_current_texture())? else {
            return Ok(());
        };
        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor {
            format: Some(self.formats.view),
            ..Default::default()
        });
        self.pipeline
            .render_world(&self.device, &self.queue, world, &view);
        self.queue.present(frame);
        Ok(())
    }

    /// Draws the world into a texture of the size of the window, reads the texture back from
    /// the GPU, and gives `done` the frame as a PNG file. A browser screenshot of a GPU canvas
    /// is not reliable. In a browser, the copy is ready at the submit of a later frame.
    pub fn capture(
        &mut self,
        world: &mut World,
        done: impl FnOnce(Result<Vec<u8>, RenderError>) + wgpu::WasmNotSend + 'static,
    ) {
        let (width, height) = (self.config.width, self.config.height);
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("phi_capture"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.formats.view,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        self.pipeline
            .render_world(&self.device, &self.queue, world, &view);
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("phi_capture_encoder"),
            });
        let readback = Readback::copy(&self.device, &mut encoder, &texture);
        self.queue.submit(Some(encoder.finish()));
        readback.read(move |pixels| {
            done(pixels.and_then(|pixels| {
                let image = image::RgbaImage::from_raw(width, height, pixels)
                    .ok_or(RenderError::ReadbackFailed)?;
                png_file(&image)
            }));
        });
    }
}
