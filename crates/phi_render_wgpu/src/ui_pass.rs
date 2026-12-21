use std::ops::Range;

use phi_render::FrameDesc;
use phi_ui::UiFonts;

use crate::engine_shaders::EngineShaders;
use crate::frame_textures::FrameTextures;
use crate::tonemap_bindings::TonemapBindings;
use crate::ui_draw_set::UiDrawSet;
use crate::ui_images::UiImages;
use crate::ui_site_pass::UiSitePass;
use crate::ui_target::UiTarget;
use crate::ui_text_error::UiTextError;
use crate::RenderError;

mod render_texture_colour;
mod ui_site;

pub(crate) use render_texture_colour::RenderTextureColour;
pub(crate) use ui_site::UiSite;

/// Draws a set of interface layers over a picture. It keeps the pipelines, buffers and glyph
/// atlas of each draw site.
pub(crate) struct UiPass {
    images: UiImages,
    /// The text pipelines of glyphon, which all sites share.
    cache: glyphon::Cache,
    sites: Vec<UiSitePass>,
    output: UiSite,
}

impl UiPass {
    /// Makes the site of the output picture in `output_format`.
    pub(crate) fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        output_format: wgpu::TextureFormat,
        shaders: &EngineShaders,
        tonemap: &TonemapBindings,
    ) -> Self {
        let mut pass = Self {
            images: UiImages::new(device, tonemap),
            cache: glyphon::Cache::new(device),
            sites: Vec::new(),
            output: UiSite::new(0),
        };
        pass.output = pass.add_site(
            device,
            queue,
            shaders,
            output_format,
            RenderTextureColour::ToneMapped,
        );
        pass
    }

    /// Makes the pipelines of a new draw site now, so its first frame has no pipeline hitch.
    pub(crate) fn add_site(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        shaders: &EngineShaders,
        format: wgpu::TextureFormat,
        render_textures: RenderTextureColour,
    ) -> UiSite {
        let site = UiSite::new(self.sites.len());
        self.sites.push(UiSitePass::new(
            device,
            queue,
            format,
            render_textures,
            shaders,
            &self.images,
            &self.cache,
        ));
        site
    }

    /// The site that draws over the output picture.
    pub(crate) fn output_site(&self) -> UiSite {
        self.output
    }

    pub(crate) fn prepare_images(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        textures: &mut FrameTextures<'_>,
    ) -> Result<(), RenderError> {
        self.images.prepare(device, queue, frame, textures)
    }

    /// Records the draw of `set` into `encoder`. It loads the target and draws over it. The
    /// text needs the fonts. Without them the pass draws only graphics, and text in the set is
    /// an error.
    pub(crate) fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        set: &UiDrawSet<'_>,
        fonts: Option<&mut UiFonts>,
        target: UiTarget<'_>,
    ) -> Result<(), UiTextError> {
        let pass = &mut self.sites[target.site.index()];
        debug_assert_eq!(
            pass.format, target.format,
            "the site draws into {:?}, not {:?}",
            pass.format, target.format
        );
        let prepared = pass.prepare_text(device, queue, set, fonts, target.size);
        let drawn = pass.draw(device, queue, encoder, set, target, &self.images);
        pass.finish_text();
        prepared.and(drawn)
    }

    /// Records the draw of `set` into the target with the text that `prepare_text` made ready
    /// at the site of the target. The set is the prepared set or its first layers.
    pub(crate) fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        set: &UiDrawSet<'_>,
        target: UiTarget<'_>,
    ) -> Result<(), UiTextError> {
        let pass = &mut self.sites[target.site.index()];
        debug_assert_eq!(
            pass.format, target.format,
            "the site draws into {:?}, not {:?}",
            pass.format, target.format
        );
        pass.draw(device, queue, encoder, set, target, &self.images)
    }

    /// Shapes and uploads the glyphs of `set` at `site` for a target of this size, for the
    /// draws of `draw` and `draw_text`. Without the fonts, text in the set is an error.
    pub(crate) fn prepare_text(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        site: UiSite,
        set: &UiDrawSet<'_>,
        fonts: Option<&mut UiFonts>,
        size: (u32, u32),
    ) -> Result<(), UiTextError> {
        self.sites[site.index()].prepare_text(device, queue, set, fonts, size)
    }

    /// Draws the text of these layers of the set that `site` prepared into `rpass`, whose target
    /// has the format of the site.
    pub(crate) fn draw_text(
        &mut self,
        site: UiSite,
        layers: Range<usize>,
        rpass: &mut wgpu::RenderPass<'_>,
    ) -> Result<(), UiTextError> {
        self.sites[site.index()].draw_text(layers, rpass)
    }

    /// Ends the text draws of `site` in this frame.
    pub(crate) fn finish_text(&mut self, site: UiSite) {
        self.sites[site.index()].finish_text();
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use phi_render::{RenderLevel, UiFrameDesc};
    use phi_ui::{DrawLayer, ElementId, ShapeKind, UiColor, UiGraphic, UiRect, UiShape};

    use super::*;
    use crate::readback::Readback;
    use crate::ui_draw_set::UiDrawSet;

    const WIDTH: u32 = 16;
    const HEIGHT: u32 = 4;

    /// A layer with one rectangle, 8 pixels wide, from `x` to the bottom of the target.
    fn rect_layer(id: u32, x: f32, color: UiColor) -> DrawLayer {
        DrawLayer {
            layer: ElementId(id),
            order: id as i32,
            bloom: false,
            graphics: vec![UiGraphic::Shape(UiShape {
                kind: ShapeKind::Rect,
                rect: UiRect::new(x, 0.0, 8.0, HEIGHT as f32),
                color,
                corner_radius: 0.0,
            })],
            texts: Vec::new(),
        }
    }

    fn device() -> (wgpu::Device, wgpu::Queue) {
        let adapter =
            crate::gpu::headless_adapter(wgpu::Backends::PRIMARY).expect("a headless GPU adapter");
        let caps = crate::RenderCaps::from_adapter(adapter, Some(RenderLevel::Full))
            .expect("Full capabilities");
        pollster::block_on(
            adapter.request_device(&crate::gpu::device_descriptor("ui_pass_test", &caps)),
        )
        .expect("headless GPU device")
    }

    /// A pass with the Full shaders and the pipelines of `format`.
    fn ui_pass(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> UiPass {
        let shaders = EngineShaders::for_level(RenderLevel::Full).expect("the Full shaders");
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 256,
            usage: wgpu::BufferUsages::UNIFORM,
            mapped_at_creation: false,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor::default());
        let tonemap = TonemapBindings::new(device, queue, &uniform, &sampler);
        UiPass::new(device, queue, format, &shaders, &tonemap)
    }

    fn target_texture(device: &wgpu::Device, format: wgpu::TextureFormat) -> wgpu::Texture {
        device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: WIDTH,
                height: HEIGHT,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        })
    }

    /// Submits `encoder` with a copy of the half-float `texture`, and gives its pixels.
    fn read_pixels(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        mut encoder: wgpu::CommandEncoder,
        texture: &wgpu::Texture,
    ) -> Vec<[f32; 4]> {
        let readback = Readback::copy_texels(device, &mut encoder, texture);
        queue.submit([encoder.finish()]);
        let (sender, receiver) = std::sync::mpsc::channel();
        readback.read_raw(move |bytes| sender.send(bytes).unwrap());
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let bytes = receiver.recv().unwrap().unwrap();
        bytes
            .as_chunks::<8>()
            .0
            .iter()
            .map(|pixel| {
                std::array::from_fn(|channel| {
                    half::f16::from_le_bytes([pixel[channel * 2], pixel[channel * 2 + 1]]).to_f32()
                })
            })
            .collect()
    }

    #[test]
    fn a_draw_set_of_the_second_of_two_layers_draws_only_its_pixels_into_a_half_float_target() {
        let (device, queue) = device();
        let format = wgpu::TextureFormat::Rgba16Float;
        let mut pass = ui_pass(&device, &queue, format);
        let mut ui = UiFrameDesc::default();
        ui.draw_list.layers = vec![
            rect_layer(1, 0.0, UiColor::hex(0xff0000)),
            rect_layer(2, 8.0, UiColor::hex(0x00ff00)),
        ];
        let mut set = UiDrawSet::all(&ui);
        set.layers.remove(0);

        let texture = target_texture(&device, format);
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        let target = UiTarget {
            view: &view,
            size: (WIDTH, HEIGHT),
            site: pass.output_site(),
            format,
        };
        pass.render(&device, &queue, &mut encoder, &set, None, target)
            .expect("the draw set draws");
        let pixels = read_pixels(&device, &queue, encoder, &texture);

        for (index, pixel) in pixels.iter().enumerate() {
            let x = index as u32 % WIDTH;
            // The pixels next to an edge of a rectangle can have a part of its colour.
            if x < 6 {
                assert_eq!(*pixel, [0.0; 4], "the first layer drew pixel {x}");
            } else if (10..14).contains(&x) {
                assert_eq!(
                    *pixel,
                    [0.0, 1.0, 0.0, 1.0],
                    "pixel {x} of the second layer"
                );
            }
        }
    }

    #[test]
    fn two_draws_of_the_same_format_in_one_encoder_each_draw_their_own_layers() {
        let (device, queue) = device();
        let format = wgpu::TextureFormat::Rgba16Float;
        let mut pass = ui_pass(&device, &queue, format);
        let mut ui = UiFrameDesc::default();
        ui.draw_list.layers = vec![
            rect_layer(1, 0.0, UiColor::hex(0xff0000)),
            rect_layer(2, 8.0, UiColor::hex(0x00ff00)),
        ];
        let all = UiDrawSet::all(&ui);
        let (first, second) = all.layers.split_at(1);
        let texture = target_texture(&device, format);
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let shaders = EngineShaders::for_level(RenderLevel::Full).expect("the Full shaders");
        let second_site = pass.add_site(
            &device,
            &queue,
            &shaders,
            format,
            RenderTextureColour::ToneMapped,
        );
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        for (layers, site) in [(first, pass.output_site()), (second, second_site)] {
            let set = UiDrawSet {
                layers: layers.to_vec(),
            };
            let target = UiTarget {
                view: &view,
                size: (WIDTH, HEIGHT),
                site,
                format,
            };
            pass.render(&device, &queue, &mut encoder, &set, None, target)
                .expect("the draw set draws");
        }
        let pixels = read_pixels(&device, &queue, encoder, &texture);

        for (index, pixel) in pixels.iter().enumerate() {
            let x = index as u32 % WIDTH;
            // The pixels next to an edge of a rectangle can have a part of its colour.
            // The half-float target can round a channel of 1 down by one step.
            let near = |want: [f32; 4]| {
                pixel
                    .iter()
                    .zip(want)
                    .all(|(got, want)| (got - want).abs() < 0.001)
            };
            if (2..6).contains(&x) {
                assert!(
                    near([1.0, 0.0, 0.0, 1.0]),
                    "pixel {x} of the first draw: {pixel:?}"
                );
            } else if (10..14).contains(&x) {
                assert!(
                    near([0.0, 1.0, 0.0, 1.0]),
                    "pixel {x} of the second draw: {pixel:?}"
                );
            }
        }
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "the site draws into Rgba16Float, not Rgba8UnormSrgb")]
    fn a_target_of_another_format_than_its_site_stops_a_debug_build() {
        let (device, queue) = device();
        let mut pass = ui_pass(&device, &queue, wgpu::TextureFormat::Rgba16Float);
        let ui = UiFrameDesc::default();
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let texture = target_texture(&device, format);
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        let target = UiTarget {
            view: &view,
            size: (WIDTH, HEIGHT),
            site: pass.output_site(),
            format,
        };
        let _ = pass.render(
            &device,
            &queue,
            &mut encoder,
            &UiDrawSet::all(&ui),
            None,
            target,
        );
    }
}
