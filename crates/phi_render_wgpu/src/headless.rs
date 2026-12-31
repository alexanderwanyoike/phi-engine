use std::path::Path;

use phi_ui::{UiFonts, UiStatus};

use crate::device_status::DeviceStatus;
use crate::pipeline_hdr::HdrPipeline;
use crate::png_file::png_file;
use crate::readback::Readback;
use phi_render::{
    headless_capture_size, FrameDesc, FrameStats, RenderLevel, HEADLESS_CAPTURE_MIN_SIDE,
};

use crate::{RenderCaps, RenderError, RenderedPng};

/// Offscreen GPU renderer for RPC/MCP `render_capture_viewport`, headless CI, and visual verification.
pub struct HeadlessRenderer {
    caps: RenderCaps,
    status: DeviceStatus,
    gpu: crate::gpu::HeadlessGpu,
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
    pub const MIN_SIDE: u32 = HEADLESS_CAPTURE_MIN_SIDE;

    pub fn new(width: u32, height: u32) -> Result<Self, RenderError> {
        Self::new_with_level(width, height, None)
    }

    pub fn new_with_level(
        width: u32,
        height: u32,
        forced: Option<RenderLevel>,
    ) -> Result<Self, RenderError> {
        if forced == Some(RenderLevel::Basic) {
            return Err(RenderError::BasicNotAvailable);
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            pollster::block_on(crate::gpu_fallback::try_backends(
                !cfg!(target_os = "macos"),
                |backend| {
                    std::future::ready(Self::new_on_backend(width, height, forced, backend.mask()))
                },
            ))
        }
        #[cfg(target_arch = "wasm32")]
        {
            Self::new_on_backend(width, height, forced, wgpu::Backends::all())
        }
    }

    fn new_on_backend(
        width: u32,
        height: u32,
        forced: Option<RenderLevel>,
        backends: wgpu::Backends,
    ) -> Result<Self, RenderError> {
        let gpu = crate::gpu::headless_gpu(backends).ok_or(RenderError::NoAdapter)?;
        Self::new_with_adapter(width, height, forced, gpu)
    }

    fn new_with_adapter(
        width: u32,
        height: u32,
        forced: Option<RenderLevel>,
        gpu: &crate::gpu::HeadlessGpu,
    ) -> Result<Self, RenderError> {
        let adapter = &gpu.adapter;
        let (w, h) = headless_capture_size(width, height);
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let caps = RenderCaps::from_adapter(adapter, forced)?.with_output_format(adapter, format);

        let (device, queue) = pollster::block_on(
            adapter.request_device(&crate::gpu::device_descriptor("phi_headless_device", &caps)),
        )?;

        let status = DeviceStatus::watch(&device);
        let pipeline = HdrPipeline::new_with_level(
            &device,
            &queue,
            format,
            w,
            h,
            caps.level,
            caps.msaa4_available,
        )?;

        let (output_texture, output_view) = output_target(&device, w, h);

        status.check()?;
        crate::gpu::log_adapter(adapter, &caps, "headless");
        Ok(Self {
            caps,
            status,
            gpu: gpu.clone(),
            device,
            queue,
            pipeline,
            output_texture,
            output_view,
            width: w,
            height: h,
        })
    }

    pub fn caps(&self) -> &RenderCaps {
        &self.caps
    }

    /// How many times the sky light cubes drew.
    #[cfg(all(test, feature = "shader-composer"))]
    pub(crate) fn sky_light_generations(&self) -> u32 {
        self.pipeline.sky_light_generations()
    }

    /// The state of each game material on this renderer.
    pub fn material_states(&self) -> phi_render::MaterialStates {
        self.pipeline.material_states()
    }

    /// The pipeline statistics of this renderer.
    pub fn frame_stats(&self) -> FrameStats {
        let mut stats = self.caps.frame_stats();
        stats.pipelines_made_during_play = self.pipeline.pipelines_made_during_play();
        stats
    }

    /// The text error of the last frame, if the interface pass could not draw all its text.
    pub fn ui_status(&self) -> &UiStatus {
        self.pipeline.ui_status()
    }

    pub fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Changes the size of the output. Scaled render textures resize on the next frame.
    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), RenderError> {
        let (width, height) = headless_capture_size(width, height);
        self.resize_output(width, height)
    }

    fn resize_output(&mut self, width: u32, height: u32) -> Result<(), RenderError> {
        self.status.check()?;
        if self.dimensions() != (width, height) {
            (self.output_texture, self.output_view) = output_target(&self.device, width, height);
            self.pipeline.resize(&self.device, width, height);
            self.width = width;
            self.height = height;
        }
        self.status.check()
    }

    /// Reads the linear RGBA pixels of a named texture after a frame.
    pub fn read_render_texture(
        &self,
        target: phi_scene::RenderTextureId,
    ) -> Result<crate::RenderTextureReadback, RenderError> {
        self.status.check()?;
        let texture = self.pipeline.render_texture(target)?;
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let readback = Readback::copy_linear(&self.device, &mut encoder, texture)?;
        self.queue.submit(Some(encoder.finish()));
        self.status.check()?;
        let (tx, rx) = std::sync::mpsc::channel();
        readback.read_raw(move |pixels| {
            let _ = tx.send(pixels);
        });
        let pixels = self.finish_readback(rx)?;
        crate::RenderTextureReadback::from_bytes(texture, &pixels)
    }

    fn render_frame(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
    ) -> Result<(), RenderError> {
        self.status.check()?;
        self.pipeline
            .render(&self.device, &self.queue, frame, fonts, &self.output_view)
    }

    /// Draws a texture at the live output size with the scene's exposure and tone map.
    /// Only a main viewport capture needs the headless minimum size.
    pub fn render_texture_to_png_bytes(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
        target: phi_scene::RenderTextureId,
        output: (u32, u32),
    ) -> Result<RenderedPng, RenderError> {
        self.resize_output(output.0.max(1), output.1.max(1))?;
        self.render_frame(frame, fonts)?;
        self.read_render_texture(target)?.into_png(&frame.post)
    }

    pub fn render_to_rgba8(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
    ) -> Result<Vec<u8>, RenderError> {
        self.render_frame(frame, fonts)?;

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("phi_readback_encoder"),
            });
        let readback = Readback::copy(&self.device, &mut encoder, &self.output_texture);
        self.queue.submit(Some(encoder.finish()));
        self.status.check()?;

        let (tx, rx) = std::sync::mpsc::channel();
        readback.read(move |pixels| {
            let _ = tx.send(pixels);
        });
        self.finish_readback(rx)
    }

    fn finish_readback(
        &self,
        rx: std::sync::mpsc::Receiver<Result<Vec<u8>, RenderError>>,
    ) -> Result<Vec<u8>, RenderError> {
        self.status.check()?;
        // A failed native device wait can panic through Device::poll. The instance poll
        // gives us the device loss callback and returns control to the capture.
        self.gpu.poll_wait();
        self.status.check()?;
        #[cfg(not(target_arch = "wasm32"))]
        let result = rx.recv();
        #[cfg(target_arch = "wasm32")]
        let result = rx.try_recv();
        self.status.check()?;
        result.map_err(|_| RenderError::ReadbackFailed)?
    }

    fn render_image(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
    ) -> Result<image::RgbaImage, RenderError> {
        let pixels = self.render_to_rgba8(frame, fonts)?;
        image::RgbaImage::from_raw(self.width, self.height, pixels)
            .ok_or(RenderError::ReadbackFailed)
    }

    /// Saves the frame in the format of the file name. Phi can encode only PNG files.
    pub fn render_to_png(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
        path: impl AsRef<Path>,
    ) -> Result<(), RenderError> {
        self.render_image(frame, fonts)?.save(path)?;
        Ok(())
    }

    /// Renders a frame and returns it as a PNG file in memory.
    pub fn render_to_png_bytes(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
    ) -> Result<Vec<u8>, RenderError> {
        png_file(&self.render_image(frame, fonts)?)
    }
}

fn output_target(device: &wgpu::Device, w: u32, h: u32) -> (wgpu::Texture, wgpu::TextureView) {
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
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

    (output_texture, output_view)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "screenshot_tests.rs"]
mod screenshot_tests;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[cfg(feature = "shader-composer")]
    #[test]
    fn a_two_pixel_screen_effect_uses_the_full_scene_attachment_size() {
        use phi_asset::{AssetPath, AssetServer, MemoryReader};
        use phi_render::{Msaa, RenderAssets};
        use phi_scene::GameMaterialLoader;
        use std::{sync::Arc, time::Duration};
        let reader = MemoryReader::default();
        let path = "assets/a.mat";
        reader
            .insert(
                path,
                br#"{"kind":"screen","shader":"assets/a.wesl"}"#.to_vec(),
            )
            .unwrap();
        reader
            .insert(
                "assets/a.wesl",
                br#"
import phi::screen::ScreenInput;
fn screen(s: ScreenInput) -> vec4<f32> { return vec4<f32>(s.size / 4.,0.,1.); }
"#
                .to_vec(),
            )
            .unwrap();
        let mut server = AssetServer::new(reader);
        server.add_loader(GameMaterialLoader);
        let mut world = phi_core::World::new();
        let cube = world.spawn();
        world.insert_component(cube, phi_core::Transform3D::default());
        world.insert_component(
            cube,
            phi_scene::Mesh3D::new(
                phi_scene::MeshShape3D::Cube,
                phi_scene::Material3D::default(),
            ),
        );
        let mut frame = FrameDesc::extract(&world);
        frame.graphics.msaa = Msaa::Off;
        frame.screen_effects.push(server.load(path).unwrap());
        server
            .wait_ready(&[AssetPath::new(path).unwrap()], Duration::from_secs(2))
            .unwrap();
        frame.assets = Arc::new(RenderAssets {
            materials: server.assets(),
            ..Default::default()
        });
        let mut renderer =
            HeadlessRenderer::new_with_level(16, 16, Some(RenderLevel::Full)).unwrap();
        renderer.pipeline.resize(&renderer.device, 2, 2);
        (renderer.output_texture, renderer.output_view) = output_target(&renderer.device, 2, 2);
        let pixels = renderer.render_to_rgba8(&frame, None).unwrap();
        assert!(
            pixels
                .chunks_exact(4)
                .all(|pixel| pixel[0] > 180 && pixel[1] > 180 && pixel[2] < 20),
            "{pixels:?}"
        );
    }

    #[test]
    fn a_device_destroyed_during_readback_gives_a_typed_loss() {
        use std::sync::mpsc::channel;
        use std::time::Duration;

        let renderer = HeadlessRenderer::new(16, 16).expect("headless renderer");
        let mut other = HeadlessRenderer::new(16, 16).expect("second headless renderer");
        let mut encoder = renderer.device.create_command_encoder(&Default::default());
        let readback = Readback::copy(&renderer.device, &mut encoder, &renderer.output_texture);
        renderer.queue.submit([encoder.finish()]);
        let (sender, receiver) = channel();
        let (mapped, mapping_started) = channel();
        let (release, resume) = channel();
        readback.read(move |result| {
            sender.send(result).unwrap();
            mapped.send(()).unwrap();
            // wgpu delivers the loss callback after the mapping callback returns.
            resume.recv_timeout(Duration::from_secs(10)).unwrap();
        });

        renderer.device.destroy();

        let result = std::thread::scope(|scope| {
            scope.spawn(|| {
                let frame = FrameDesc::extract(&phi_core::World::new());
                other.render_to_rgba8(&frame, None).unwrap();
            });
            mapping_started
                .recv_timeout(Duration::from_secs(10))
                .unwrap();
            let (started, capture_started) = channel();
            let (done, capture) = channel();
            let renderer = &renderer;
            scope.spawn(move || {
                started.send(()).unwrap();
                done.send(renderer.finish_readback(receiver)).unwrap();
            });
            capture_started.recv().unwrap();
            let early_result = capture.recv_timeout(Duration::from_millis(250));
            release.send(()).unwrap();
            early_result.unwrap_or_else(|_| capture.recv().unwrap())
        });
        assert!(
            matches!(result, Err(RenderError::DeviceLost(_))),
            "expected device loss, got {:?}",
            result.as_ref().map(Vec::len)
        );
    }

    #[test]
    fn frame_stats_count_a_glyphon_pipeline_made_after_warmup() {
        for level in [RenderLevel::Full, RenderLevel::Standard] {
            let renderer =
                HeadlessRenderer::new_with_level(64, 64, Some(level)).expect("headless renderer");
            assert_eq!(renderer.caps().level, level);
            assert_eq!(renderer.frame_stats().pipelines_made_during_play, 0);

            let count = || {
                renderer
                    .device
                    .get_internal_counters()
                    .hal
                    .render_pipelines
                    .read()
            };
            let before = count();
            let make_text_pass = || {
                let mut atlas = glyphon::TextAtlas::new(
                    &renderer.device,
                    &renderer.queue,
                    &glyphon::Cache::new(&renderer.device),
                    wgpu::TextureFormat::Rgba8UnormSrgb,
                );
                let text = crate::ui_text::new_text_renderer(&mut atlas, &renderer.device);
                (atlas, text)
            };
            let new_text_pass = make_text_pass();
            assert_eq!(count() - before, 1, "Glyphon made a new pipeline");
            assert_eq!(
                renderer.frame_stats().pipelines_made_during_play,
                1,
                "{level:?} must count pipelines from outside the engine"
            );

            drop(new_text_pass);
            renderer
                .device
                .poll(wgpu::PollType::wait_indefinitely())
                .expect("finish releasing the pipeline");
            assert_eq!(count(), before, "Glyphon released the pipeline");
            assert_eq!(
                renderer.frame_stats().pipelines_made_during_play,
                1,
                "{level:?} must keep counting the released pipeline"
            );

            let _replacement = make_text_pass();
            assert_eq!(count() - before, 1, "Glyphon made a replacement pipeline");
            assert_eq!(
                renderer.frame_stats().pipelines_made_during_play,
                2,
                "{level:?} must count the replacement pipeline"
            );
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "texture_store_tests.rs"]
mod texture_store_tests;

#[cfg(all(test, target_os = "linux", feature = "shader-composer"))]
#[path = "vertex_memory_tests.rs"]
mod vertex_memory_tests;

#[cfg(test)]
#[path = "draw_order_tests.rs"]
mod draw_order_tests;

#[cfg(test)]
#[path = "visibility_tests.rs"]
mod visibility_tests;
