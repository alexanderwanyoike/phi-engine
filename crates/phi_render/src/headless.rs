use std::path::Path;

use phi_core::World;

use crate::pipeline_hdr::HdrPipeline;
use crate::png_file::png_file;
use crate::readback::Readback;
use crate::RenderError;

/// Offscreen GPU renderer for RPC/MCP `render_capture_viewport`, headless CI, and visual verification.
pub struct HeadlessRenderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: HdrPipeline,
    output_texture: wgpu::Texture,
    output_view: wgpu::TextureView,
    width: u32,
    height: u32,
}

impl HeadlessRenderer {
    /// The smallest width and height. A smaller size gives a picture of this size.
    pub const MIN_SIDE: u32 = 16;

    pub fn new(width: u32, height: u32) -> Result<Self, RenderError> {
        let w = width.max(Self::MIN_SIDE);
        let h = height.max(Self::MIN_SIDE);
        let adapter = crate::gpu::headless_adapter().ok_or(RenderError::NoAdapter)?;

        let info = adapter.get_info();
        tracing::info!(
            adapter = %info.name,
            backend = ?info.backend,
            "Initialized Phi headless wgpu renderer"
        );

        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("phi_headless_device"),
                required_features: crate::spike::features(adapter),
                required_limits: crate::gpu::required_limits(adapter.limits()),
                memory_hints: wgpu::MemoryHints::Performance,
            },
            None,
        ))?;
        crate::spike::load_pipeline_cache(&device);

        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let pipeline = HdrPipeline::new(&device, &queue, format, w, h);

        let output_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("phi_headless_output"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let output_view = output_texture.create_view(&wgpu::TextureViewDescriptor::default());

        Ok(Self {
            device,
            queue,
            pipeline,
            output_texture,
            output_view,
            width: w,
            height: h,
        })
    }

    /// SPIKE: draws one frame into the output texture with no readback, and gives the
    /// submission so that the caller can limit the frames in flight.
    pub fn spike_render_frame(&mut self, world: &mut World) -> wgpu::SubmissionIndex {
        self.pipeline
            .render_world(&self.device, &self.queue, world, &self.output_view);
        // An empty submit gives the index of the frame submit, which render_world made.
        self.queue.submit(std::iter::empty())
    }

    /// SPIKE: waits until the GPU has done the submission.
    pub fn spike_wait(&self, submission: wgpu::SubmissionIndex) {
        self.device
            .poll(wgpu::Maintain::WaitForSubmissionIndex(submission));
    }

    /// SPIKE: the GPU pass times of the oldest finished frame.
    pub fn spike_pass_times(&mut self) -> Option<crate::spike::PassTimes> {
        self.device.poll(wgpu::Maintain::Poll);
        self.pipeline.spike_pass_times(&self.queue)
    }

    pub fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    pub fn render_to_rgba8(&mut self, world: &mut World) -> Result<Vec<u8>, RenderError> {
        self.pipeline
            .render_world(&self.device, &self.queue, world, &self.output_view);

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("phi_readback_encoder"),
            });
        let readback = Readback::copy(&self.device, &mut encoder, &self.output_texture);
        self.queue.submit(Some(encoder.finish()));

        let (tx, rx) = std::sync::mpsc::channel();
        readback.read(move |pixels| {
            let _ = tx.send(pixels);
        });
        self.device.poll(wgpu::Maintain::Wait);
        rx.recv().map_err(|_| RenderError::ReadbackFailed)?
    }

    fn render_image(&mut self, world: &mut World) -> Result<image::RgbaImage, RenderError> {
        let pixels = self.render_to_rgba8(world)?;
        image::RgbaImage::from_raw(self.width, self.height, pixels)
            .ok_or(RenderError::ReadbackFailed)
    }

    /// Saves the frame in the format of the file name. Phi can encode only PNG files.
    pub fn render_to_png(
        &mut self,
        world: &mut World,
        path: impl AsRef<Path>,
    ) -> Result<(), RenderError> {
        self.render_image(world)?.save(path)?;
        Ok(())
    }

    /// Renders a frame and returns it as a PNG file in memory.
    pub fn render_to_png_bytes(&mut self, world: &mut World) -> Result<Vec<u8>, RenderError> {
        png_file(&self.render_image(world)?)
    }
}
