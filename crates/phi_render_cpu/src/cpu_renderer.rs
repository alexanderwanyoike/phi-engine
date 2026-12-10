use std::time::Duration;
#[cfg(not(target_arch = "wasm32"))]
use std::{io::Cursor, path::Path};

use cosmic_text::SwashCache;
use phi_render::{CaptureCallback, FrameDesc, FrameStats, RenderInfo, RenderLevel, RgbaImage};
use phi_ui::{UiFonts, UiStatus};
use tiny_skia::{FilterQuality, Pixmap, PixmapPaint, Transform};

use crate::{
    cpu_images::CpuImages, hdr_image::HdrImage, post_process::PostProcess, scene_2d::Scene2d,
    scene_3d::Scene3d, ui_pass, CpuRenderError,
};

/// Draws the Basic level scene at half size and the interface at output size.
pub struct CpuRenderer {
    scene: HdrImage,
    scene_2d: Scene2d,
    scene_3d: Scene3d,
    post: PostProcess,
    images: CpuImages,
    picture: Pixmap,
    upscale_h: Vec<[u16; 3]>,
    cache: SwashCache,
    stats: FrameStats,
    ui_status: UiStatus,
}

impl CpuRenderer {
    /// Allocates the CPU renderer. A zero dimension is treated as one pixel.
    pub fn new(width: u32, height: u32) -> Result<Self, CpuRenderError> {
        let (width, height) = (width.max(1), height.max(1));
        Ok(Self {
            scene: HdrImage::new(width.div_ceil(2), height.div_ceil(2))?,
            picture: alloc_picture(width, height)?,
            upscale_h: Vec::new(),
            scene_2d: Scene2d::default(),
            scene_3d: Scene3d::default(),
            post: PostProcess::default(),
            images: CpuImages::default(),
            cache: SwashCache::new(),
            stats: FrameStats::new(RenderInfo {
                level: RenderLevel::Basic,
                adapter: "CPU".to_owned(),
            }),
            ui_status: UiStatus::default(),
        })
    }

    /// The output size in physical pixels.
    pub fn dimensions(&self) -> (u32, u32) {
        (self.picture.width(), self.picture.height())
    }

    /// Size of the scene buffer before scaling up.
    pub fn scene_dimensions(&self) -> (u32, u32) {
        (self.scene.width, self.scene.height)
    }

    /// The opaque RGBA8 picture of the last frame.
    pub fn rgba(&self) -> &[u8] {
        self.picture.data()
    }

    /// Updates the renderer's timing from the window host.
    pub fn record_frame_timing(&mut self, interval: Duration, cpu_time: Duration) {
        self.stats.record_timing(interval, cpu_time);
    }

    /// Draws the frame into the CPU picture.
    pub fn render(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
    ) -> Result<(), CpuRenderError> {
        self.images.prepare(&frame.assets.images);
        if frame.meshes.is_empty() {
            self.scene_2d
                .draw(&mut self.scene, frame, &mut self.images)?;
        } else {
            self.scene_3d.draw(&mut self.scene, frame)?;
            self.scene_2d
                .draw_sprites(&mut self.scene, frame, &mut self.images)?;
        }
        let (width, height) = self.dimensions();
        let scene = self
            .post
            .picture(&self.scene, &frame.post, (width, height))?;
        if width == scene.width() * 2 && height == scene.height() * 2 {
            upscale_2x_bilinear(scene, &mut self.picture, &mut self.upscale_h);
        } else {
            let scale = Transform::from_scale(
                width as f32 / scene.width() as f32,
                height as f32 / scene.height() as f32,
            );
            self.picture.draw_pixmap(
                0,
                0,
                scene.as_ref(),
                &PixmapPaint {
                    quality: FilterQuality::Bilinear,
                    ..Default::default()
                },
                scale,
                None,
            );
        }
        match ui_pass::draw(&mut self.picture, &frame.ui, fonts, &mut self.cache) {
            Ok(()) => self.ui_status.clear_text_error(),
            Err(error) => {
                let error = error.to_string();
                if self.ui_status.report_text_error(&error) {
                    tracing::error!(%error, "The interface cannot draw its text");
                }
            }
        }
        Ok(())
    }

    /// Gives the text error from the last frame, if the frame could not draw all its text.
    pub fn ui_status(&self) -> &UiStatus {
        &self.ui_status
    }

    /// Draws and encodes a PNG frame in memory.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn render_to_png_bytes(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
    ) -> Result<Vec<u8>, CpuRenderError> {
        self.render(frame, fonts)?;
        let mut bytes = Cursor::new(Vec::new());
        self.image()?
            .write_to(&mut bytes, image::ImageFormat::Png)?;
        Ok(bytes.into_inner())
    }

    /// Draws a frame and saves it to a PNG file.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn render_to_png(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
        path: impl AsRef<Path>,
    ) -> Result<(), CpuRenderError> {
        self.render(frame, fonts)?;
        self.image()?
            .save_with_format(path, image::ImageFormat::Png)?;
        Ok(())
    }

    fn image(&self) -> Result<RgbaImage, CpuRenderError> {
        let (width, height) = self.dimensions();
        RgbaImage::from_raw(width, height, self.rgba().to_vec())
            .ok_or(CpuRenderError::TargetSize { width, height })
    }

    /// The level of the software renderer.
    pub fn level(&self) -> RenderLevel {
        RenderLevel::Basic
    }

    /// Changes the scene and picture size in physical pixels.
    pub fn resize(&mut self, width: u32, height: u32) -> Result<(), CpuRenderError> {
        if width == 0 || height == 0 || self.dimensions() == (width, height) {
            return Ok(());
        }
        let scene = HdrImage::new(width.div_ceil(2), height.div_ceil(2))?;
        let picture = alloc_picture(width, height)?;
        self.scene = scene;
        self.picture = picture;
        Ok(())
    }

    /// Draws the frame and gives the callback the RGBA pixels.
    pub fn capture(
        &mut self,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
        done: CaptureCallback<CpuRenderError>,
    ) {
        done(self.render(frame, fonts).and_then(|()| self.image()));
    }

    /// The latest rendering statistics.
    pub fn stats(&self) -> FrameStats {
        self.stats.clone()
    }
}

fn alloc_picture(width: u32, height: u32) -> Result<Pixmap, CpuRenderError> {
    Pixmap::new(width, height).ok_or(CpuRenderError::TargetSize { width, height })
}

/// Exact 2x bilinear upscale of an opaque RGBA8 scene buffer using `[3, 1]/4` horizontal and
/// vertical integer taps (equivalent to `(9*c + 3*nx + 3*ny + nxy + 8) >> 4`).
fn upscale_2x_bilinear(src: &Pixmap, dst: &mut Pixmap, horiz_rows: &mut Vec<[u16; 3]>) {
    let sw = src.width() as usize;
    let sh = src.height() as usize;
    let dw = dst.width() as usize;
    let src_px = src.data().as_chunks::<4>().0;
    let dst_px = dst.data_mut().as_chunks_mut::<4>().0;

    // Pre-filter all source rows horizontally into `sh x dw` (values in 0..=1020).
    horiz_rows.resize(sh * dw, [0; 3]);
    for sy in 0..sh {
        let srow = &src_px[sy * sw..(sy + 1) * sw];
        let hrow = &mut horiz_rows[sy * dw..(sy + 1) * dw];
        let last = sw - 1;
        for sx in 0..sw {
            let c = srow[sx];
            let l = srow[sx.saturating_sub(1)];
            let r = srow[(sx + 1).min(last)];
            hrow[sx * 2] = [
                u16::from(c[0]) * 3 + u16::from(l[0]),
                u16::from(c[1]) * 3 + u16::from(l[1]),
                u16::from(c[2]) * 3 + u16::from(l[2]),
            ];
            hrow[sx * 2 + 1] = [
                u16::from(c[0]) * 3 + u16::from(r[0]),
                u16::from(c[1]) * 3 + u16::from(r[1]),
                u16::from(c[2]) * 3 + u16::from(r[2]),
            ];
        }
    }

    let last_y = sh - 1;
    for sy in 0..sh {
        let cur = &horiz_rows[sy * dw..(sy + 1) * dw];
        let prev = &horiz_rows[sy.saturating_sub(1) * dw..(sy.saturating_sub(1) + 1) * dw];
        let next = &horiz_rows[(sy + 1).min(last_y) * dw..((sy + 1).min(last_y) + 1) * dw];

        let dst_top = &mut dst_px[(sy * 2) * dw..(sy * 2 + 1) * dw];
        for x in 0..dw {
            let c = cur[x];
            let p = prev[x];
            dst_top[x] = [
                ((c[0] * 3 + p[0] + 8) >> 4) as u8,
                ((c[1] * 3 + p[1] + 8) >> 4) as u8,
                ((c[2] * 3 + p[2] + 8) >> 4) as u8,
                255,
            ];
        }

        let dst_bot = &mut dst_px[(sy * 2 + 1) * dw..(sy * 2 + 2) * dw];
        for x in 0..dw {
            let c = cur[x];
            let n = next[x];
            dst_bot[x] = [
                ((c[0] * 3 + n[0] + 8) >> 4) as u8,
                ((c[1] * 3 + n[1] + 8) >> 4) as u8,
                ((c[2] * 3 + n[2] + 8) >> 4) as u8,
                255,
            ];
        }
    }
}
