use std::time::Duration;

use web_time::Instant;

use std::sync::Arc;

use phi_ui::UiFonts;

use crate::device_status::DeviceStatus;
use crate::pipeline_hdr::HdrPipeline;
use crate::png_file::png_file;
use crate::present_mode::present_mode;
use crate::readback::Readback;
use crate::surface_formats::SurfaceFormats;
use crate::surface_frame::surface_frame;
use phi_render::{
    DisplaySettings, FrameDesc, FramePresentation, FrameRenderer, FrameStats, RenderLevel,
    RgbaImage,
};

use crate::{RenderCaps, RenderError};

/// Interactive windowed renderer backed by `winit` + `wgpu`.
pub struct WindowedRenderer {
    caps: RenderCaps,
    status: DeviceStatus,
    #[cfg(not(target_arch = "wasm32"))]
    backend: crate::gpu_fallback::GpuBackend,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    formats: SurfaceFormats,
    pipeline: HdrPipeline,
    stats: FrameStats,
}

impl WindowedRenderer {
    /// Starts the renderer when the GPU device is ready.
    ///
    /// docs/RENDERING.md (Graphics Start) gives the reason that this is a future.
    pub async fn new(window: Arc<winit::window::Window>) -> Result<Self, RenderError> {
        Self::new_with_level(window, None).await
    }

    pub async fn new_with_level(
        window: Arc<winit::window::Window>,
        forced: Option<RenderLevel>,
    ) -> Result<Self, RenderError> {
        if forced == Some(RenderLevel::Basic) {
            return Err(RenderError::BasicNotAvailable);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            crate::gpu_fallback::try_backends(!cfg!(target_os = "macos"), |backend| {
                Self::new_on_backend(Arc::clone(&window), forced, backend.mask())
            })
            .await
        }
        #[cfg(target_arch = "wasm32")]
        {
            Self::new_on_backend(window, forced, wgpu::Backends::all()).await
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub async fn new_opengl(window: Arc<winit::window::Window>) -> Result<Self, RenderError> {
        Self::new_on_backend(
            window,
            Some(RenderLevel::Standard),
            crate::gpu_fallback::GpuBackend::OpenGl.mask(),
        )
        .await
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn can_fallback_after_graphics_failure(&self, error: &RenderError) -> bool {
        self.backend
            .can_fallback_after_failure(error, !cfg!(target_os = "macos"))
    }

    async fn new_on_backend(
        window: Arc<winit::window::Window>,
        forced: Option<RenderLevel>,
        backends: wgpu::Backends,
    ) -> Result<Self, RenderError> {
        if backends.is_empty() {
            return Err(RenderError::NoAdapter);
        }
        let size = window.inner_size();
        let width = size.width.max(1);
        let height = size.height.max(1);

        let power_preference = wgpu::PowerPreference::HighPerformance;
        let mut descriptor =
            wgpu::InstanceDescriptor::new_with_display_handle(Box::new(Arc::clone(&window)));
        // docs/RENDERING.md (GPU Choice in the Browser) gives the reason for this option.
        descriptor.backend_options.gl.webgl_power_preference = power_preference;
        descriptor.backends = backends;
        let instance = wgpu::Instance::new(descriptor);
        let surface = instance.create_surface(window)?;
        let adapter = instance
            .request_adapter(&crate::gpu::preferred_adapter_options(Some(&surface)))
            .await
            .map_err(|_| RenderError::NoAdapter)?;
        let render_caps = RenderCaps::from_adapter(&adapter, forced)?;

        let (device, queue) = adapter
            .request_device(&crate::gpu::device_descriptor(
                "phi_window_device",
                &render_caps,
            ))
            .await?;

        let status = DeviceStatus::watch(&device);
        let caps = surface.get_capabilities(&adapter);
        let formats =
            SurfaceFormats::choose(&caps.formats).ok_or(RenderError::UnsupportedSurface)?;

        let render_caps = render_caps.with_output_format(&adapter, formats.view);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: formats.surface,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width,
            height,
            present_mode: present_mode(DisplaySettings::default().vsync),
            alpha_mode: caps.alpha_modes[0],
            view_formats: formats.extra_view_formats(),
            desired_maximum_frame_latency: 2,
        };
        status.configure_surface(|| surface.configure(&device, &config))?;

        let pipeline = HdrPipeline::new_with_level(
            &device,
            &queue,
            formats.view,
            width,
            height,
            render_caps.level,
            render_caps.msaa4_available,
        )?;
        status.check()?;
        crate::gpu::log_adapter(&adapter, &render_caps, "window");
        let stats = render_caps.frame_stats();
        Ok(Self {
            caps: render_caps,
            status,
            #[cfg(not(target_arch = "wasm32"))]
            backend: if adapter.get_info().backend == wgpu::Backend::Gl {
                crate::gpu_fallback::GpuBackend::OpenGl
            } else {
                crate::gpu_fallback::GpuBackend::Primary
            },
            surface,
            device,
            queue,
            config,
            formats,
            pipeline,
            stats,
        })
    }

    /// Records the timing of the window host's frame, including its update and draw work.
    pub fn record_frame_timing(
        &mut self,
        interval: std::time::Duration,
        cpu_time: std::time::Duration,
    ) {
        self.stats.record_timing(interval, cpu_time);
    }

    pub(crate) fn material_states(&self) -> phi_render::MaterialStates {
        self.pipeline.material_states()
    }

    /// The latest timing, GPU information and pipeline count of this renderer.
    pub fn frame_stats(&self) -> FrameStats {
        let mut stats = self.stats.clone();
        stats.pipelines_made_during_play = self.pipeline.pipelines_made_during_play();
        stats
    }

    pub fn caps(&self) -> &RenderCaps {
        &self.caps
    }

    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), RenderError> {
        if width == 0 || height == 0 || (width, height) == (self.config.width, self.config.height) {
            return Ok(());
        }
        self.config.width = width;
        self.config.height = height;
        self.status
            .configure_surface(|| self.surface.configure(&self.device, &self.config))?;
        self.pipeline.resize(&self.device, width, height);
        self.status.check()
    }

    /// From the next frame, waits for each refresh of the display, or does not wait.
    pub fn set_vsync(&mut self, vsync: bool) -> Result<(), RenderError> {
        let mode = present_mode(vsync);
        if self.config.present_mode != mode {
            self.config.present_mode = mode;
            self.status
                .configure_surface(|| self.surface.configure(&self.device, &self.config))?;
        }
        Ok(())
    }

    /// Draws a frame without reporting the presentation outcome.
    ///
    /// # Errors
    /// Returns the same errors as [`Self::present_frame`].
    pub fn render(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
    ) -> Result<(), RenderError> {
        self.present_frame(frame, fonts).map(|_| ())
    }

    /// Draws a frame and reports whether it was submitted for presentation.
    ///
    /// An occluded surface gives [`FramePresentation::Skipped`].
    ///
    /// # Errors
    /// Returns [`RenderError`] if surface acquisition or GPU work fails.
    pub fn present_frame(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
    ) -> Result<FramePresentation, RenderError> {
        self.present_frame_timed(frame, fonts)
            .map(|(presentation, _)| presentation)
    }

    /// Measures draw work on the CPU between acquiring the image and presenting it.
    ///
    /// # Errors
    /// Returns the same errors as [`Self::present_frame`].
    pub fn present_frame_timed(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
    ) -> Result<(FramePresentation, Duration), RenderError> {
        self.status.check()?;
        let acquired = surface_frame(self.surface.get_current_texture());
        self.status.check()?;
        let Some(surface_texture) = acquired? else {
            return Ok((FramePresentation::Skipped, Duration::ZERO));
        };
        let work_started = Instant::now();
        let view = surface_texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor {
                format: Some(self.formats.view),
                ..Default::default()
            });
        self.pipeline
            .render(&self.device, &self.queue, frame, fonts, &view)?;
        self.status.check()?;
        let cpu_work = work_started.elapsed();
        self.queue.present(surface_texture);
        self.status.check()?;
        Ok((FramePresentation::Submitted, cpu_work))
    }

    /// Draws the frame into a texture of the size of the window, reads the texture back from
    /// the GPU, and gives `done` the frame as a PNG file. A browser screenshot of a GPU canvas
    /// is not reliable. In a browser, the copy is ready at the submit of a later frame.
    pub fn capture(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
        done: impl FnOnce(Result<Vec<u8>, RenderError>) + wgpu::WasmNotSend + 'static,
    ) {
        FrameRenderer::capture(
            self,
            frame,
            fonts,
            Box::new(move |result| done(result.and_then(|image| png_file(&image)))),
        );
    }

    pub(crate) fn capture_rgba(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
        done: impl FnOnce(Result<RgbaImage, RenderError>) + wgpu::WasmNotSend + 'static,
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
        if let Err(error) = self
            .pipeline
            .render(&self.device, &self.queue, frame, fonts, &view)
        {
            done(Err(error));
            return;
        }
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("phi_capture_encoder"),
            });
        let readback = Readback::copy(&self.device, &mut encoder, &texture);
        self.queue.submit(Some(encoder.finish()));
        readback.read(move |pixels| {
            done(pixels.and_then(|pixels| {
                RgbaImage::from_raw(width, height, pixels).ok_or(RenderError::ReadbackFailed)
            }));
        });
    }
}
