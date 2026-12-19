use std::{collections::BTreeSet, time::Duration};
#[cfg(not(target_arch = "wasm32"))]
use std::{io::Cursor, path::Path};

use cosmic_text::SwashCache;
use phi_asset::AssetPath;
use phi_render::{CaptureCallback, FrameDesc, FrameStats, RenderInfo, RenderLevel, RgbaImage};
use phi_ui::{UiFonts, UiStatus};
use tiny_skia::{FilterQuality, Pixmap, PixmapPaint, Transform};

use crate::{
    cpu_images::CpuImages, hdr_image::HdrImage, particles, post_process, scene_2d,
    scene_3d::Scene3d, ui_pass, CpuRenderError,
};

/// Draws the Basic level scene at half size and the interface at output size.
pub struct CpuRenderer {
    scene: HdrImage,
    scene_3d: Scene3d,
    images: CpuImages,
    picture: Pixmap,
    cache: SwashCache,
    stats: FrameStats,
    ui_status: UiStatus,
    reported_materials: BTreeSet<AssetPath>,
}

impl CpuRenderer {
    /// Allocates the CPU renderer. A zero dimension is treated as one pixel.
    pub fn new(width: u32, height: u32) -> Result<Self, CpuRenderError> {
        let (width, height) = (width.max(1), height.max(1));
        Ok(Self {
            scene: HdrImage::new(width.div_ceil(2), height.div_ceil(2))?,
            picture: alloc_picture(width, height)?,
            scene_3d: Scene3d::default(),
            images: CpuImages::default(),
            cache: SwashCache::new(),
            stats: FrameStats::new(RenderInfo {
                level: RenderLevel::Basic,
                adapter: "CPU".to_owned(),
            }),
            ui_status: UiStatus::default(),
            reported_materials: BTreeSet::new(),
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
        let files = frame
            .meshes
            .iter()
            .filter_map(|mesh| mesh.material.file)
            .chain(frame.screen_effects.iter().copied())
            .chain(frame.sky.material);
        for material in files.filter_map(|handle| frame.assets.materials.get(handle)) {
            if !self.reported_materials.contains(material.path()) {
                tracing::info!("Basic draws {} with its built-in values", material.path());
                self.reported_materials.insert(material.path().clone());
            }
        }
        self.images.prepare(&frame.assets.images);
        let particles_3d = frame.particles.draws_3d(&frame.camera_3d);
        if frame.meshes.is_empty() && particles_3d.is_empty() {
            scene_2d::draw(&mut self.scene, frame, &mut self.images)?;
        } else {
            self.scene_3d.draw(&mut self.scene, frame)?;
            particles::draw_3d(
                &mut self.scene,
                &self.scene_3d,
                frame,
                &particles_3d,
                &mut self.images,
            )?;
            scene_2d::draw_sprites(&mut self.scene, frame, &mut self.images)?;
        }
        let (width, height) = self.dimensions();
        let scene = post_process::picture(&self.scene, &frame.post, (width, height))?;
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
        match ui_pass::draw(
            &mut self.picture,
            &frame.ui,
            fonts,
            &mut self.cache,
            &frame.assets.images,
            &mut self.images,
        ) {
            Ok(()) => self.ui_status.clear_text_error(),
            Err(error @ (CpuRenderError::NoFonts | CpuRenderError::MissingText(_))) => {
                let error = error.to_string();
                if self.ui_status.report_text_error(&error) {
                    tracing::error!(%error, "The interface cannot draw its text");
                }
            }
            Err(error) => return Err(error),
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

#[cfg(test)]
mod tests {
    use super::*;
    use phi_asset::{AssetServer, MemoryReader};
    use phi_core::World;
    use phi_render::RenderAssets;
    use phi_scene::GameMaterialLoader;
    use std::sync::Arc;

    #[test]
    fn basic_skips_screen_shaders_and_reports_each_file_once() {
        let reader = MemoryReader::default();
        reader
            .insert(
                "assets/tone.mat",
                br#"{"kind":"screen","shader":"assets/tone.wesl"}"#.to_vec(),
            )
            .unwrap();
        reader.insert("assets/tone.wesl", Vec::new()).unwrap();
        let mut server = AssetServer::new(reader);
        server.add_loader(GameMaterialLoader);
        let mut frame = FrameDesc::extract(&World::new());
        let mut renderer = CpuRenderer::new(32, 32).unwrap();
        renderer.render(&frame, None).unwrap();
        let plain = renderer.rgba().to_vec();
        let file = server.load("assets/tone.mat").unwrap();
        server
            .wait_ready(
                &[AssetPath::new("assets/tone.mat").unwrap()],
                Duration::from_secs(2),
            )
            .unwrap();
        frame.screen_effects.push(file);
        frame.assets = Arc::new(RenderAssets {
            materials: server.assets(),
            ..Default::default()
        });
        for _ in 0..2 {
            renderer.render(&frame, None).unwrap();
            assert_eq!(renderer.rgba(), plain);
            assert_eq!(renderer.reported_materials.len(), 1);
        }
    }

    #[test]
    fn basic_draws_the_gradient_for_a_game_sky_and_reports_its_file_once() {
        let reader = MemoryReader::default();
        reader
            .insert(
                "assets/sky.mat",
                br#"{"kind":"sky","shader":"assets/sky.wesl"}"#.to_vec(),
            )
            .unwrap();
        reader.insert("assets/sky.wesl", Vec::new()).unwrap();
        let mut server = AssetServer::new(reader);
        server.add_loader(GameMaterialLoader);
        let mut frame = FrameDesc::extract(&World::new());
        let mut renderer = CpuRenderer::new(32, 32).unwrap();
        renderer.render(&frame, None).unwrap();
        let gradient = renderer.rgba().to_vec();
        let file = server.load("assets/sky.mat").unwrap();
        server
            .wait_ready(
                &[AssetPath::new("assets/sky.mat").unwrap()],
                Duration::from_secs(2),
            )
            .unwrap();
        frame.sky.material = Some(file);
        frame.assets = Arc::new(RenderAssets {
            materials: server.assets(),
            ..Default::default()
        });
        for _ in 0..2 {
            renderer.render(&frame, None).unwrap();
            assert_eq!(renderer.rgba(), gradient);
            assert_eq!(renderer.reported_materials.len(), 1);
        }
    }
}
