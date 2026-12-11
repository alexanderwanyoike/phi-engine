use phi_render::{FrameDesc, RenderLevel, BLOOM_FILTER_RADIUS};
use phi_ui::UiFonts;

use crate::{ui_target::UiTarget, RenderError};

use super::{
    BloomParams, Camera2DUniform, HdrPipeline, PostProcessUniform, SceneAttachments,
    HDR_BLOOM_SUM_LIMIT,
};

impl HdrPipeline {
    /// Draws the frame with the selected GPU level and the interface into `output_view`.
    /// The interface pass draws only shapes when the fonts are absent.
    pub fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        fonts: Option<&mut UiFonts>,
        output_view: &wgpu::TextureView,
    ) -> Result<(), RenderError> {
        self.textures.prepare(&frame.assets.images);
        let samples = frame.graphics.msaa.effective(self.msaa4_available);
        if self.attachments.samples != samples {
            self.attachments = SceneAttachments::new(
                device,
                (self.targets.width, self.targets.height),
                self.target_config.format,
                samples,
            );
        }
        let camera = &frame.camera_2d;
        let pp = &frame.post;
        let standard = self.target_config.level == RenderLevel::Standard;
        let bloom_enabled = pp.bloom_enabled && (!standard || pp.bloom_intensity != 0.0);
        let fxaa_enabled = frame
            .graphics
            .effective_fxaa(self.target_config.level, self.msaa4_available);
        self.fxaa.prepare(device, &self.sampler, fxaa_enabled);
        let scene_output = self.fxaa.input().unwrap_or(output_view);
        let scene_output_format = if fxaa_enabled {
            self.fxaa.format()
        } else {
            self.output_format
        };
        let direct = standard && !bloom_enabled && self.target_config.format == scene_output_format;

        let aspect = self.targets.width as f32 / self.targets.height.max(1) as f32;
        let half_h = camera.half_height.max(0.5);
        let half_w = half_h * aspect;

        queue.write_buffer(
            &self.cam_buf,
            0,
            bytemuck::bytes_of(&Camera2DUniform {
                view_pos: [camera.position.x, camera.position.y],
                half_size: [half_w, half_h],
                clear_color: camera.clear_color.to_array(),
            }),
        );

        let (threshold, knee) = if self.target_config.level == RenderLevel::Standard {
            let map = |value| {
                phi_render::map_tone(phi_core::Vec3::splat(value * pp.exposure), pp.tonemap).x
            };
            let lower = map((pp.bloom_threshold - pp.bloom_knee).max(0.0));
            let upper = map(pp.bloom_threshold + pp.bloom_knee);
            (map(pp.bloom_threshold), (upper - lower) * 0.5)
        } else {
            (pp.bloom_threshold, pp.bloom_knee)
        };
        queue.write_buffer(
            &self.targets.prefilter_buf,
            0,
            bytemuck::bytes_of(&BloomParams {
                texel_size: [
                    1.0 / self.targets.width.max(1) as f32,
                    1.0 / self.targets.height.max(1) as f32,
                ],
                threshold,
                knee,
                filter_radius: BLOOM_FILTER_RADIUS,
                _pad0: 0.0,
                max_input: HDR_BLOOM_SUM_LIMIT / self.targets.bloom_mips.len() as f32,
                _pad1: 0.0,
            }),
        );

        queue.write_buffer(
            &self.pp_buf,
            0,
            bytemuck::bytes_of(&PostProcessUniform {
                bloom_intensity: pp.bloom_intensity,
                exposure: pp.exposure,
                saturation: pp.saturation,
                vibrance: pp.vibrance,
                contrast: pp.contrast,
                bloom_enabled: u32::from(bloom_enabled),
                grade_in_scene: u32::from(direct),
                tonemap: pp.tonemap as u32,
                target_size: [self.targets.width as f32, self.targets.height as f32],
                vignette: pp.vignette,
                raw_scene: 0,
            }),
        );

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("phi_frame_encoder"),
        });

        self.render_textures.prepare(
            device,
            &mut encoder,
            &frame.render_textures,
            self.output_size,
            self.target_config.level,
        )?;
        let sprites = self.sprites.prepare(
            device,
            queue,
            frame,
            &mut self.textures,
            &self.render_textures,
        )?;
        self.pass_3d.retain_texture_views(&frame.views);
        let prepared = (!frame.meshes.is_empty() || !frame.views.is_empty())
            .then(|| {
                self.pass_3d.prepare(
                    device,
                    queue,
                    frame,
                    (self.targets.width, self.targets.height),
                    &mut self.textures,
                    &self.render_textures,
                )
            })
            .transpose()?;
        let draw_ranges = prepared
            .as_ref()
            .filter(|_| !frame.meshes.is_empty())
            .map(|views| views.main.as_slice());
        if let Some(views) = &prepared {
            self.pass_3d.draw_shadow(&mut encoder, &views.main);
            self.pass_3d.update_sky_light(&mut encoder);
            for view in &views.textures {
                let target = self.render_textures.get(view.view.target)?;
                let clear = match view.view.clear {
                    phi_scene::CameraClear::Sky => wgpu::Color::BLACK,
                    phi_scene::CameraClear::Color(color) => wgpu::Color {
                        r: color.r as f64,
                        g: color.g as f64,
                        b: color.b as f64,
                        a: color.a as f64,
                    },
                };
                let mut pass = target.begin(&mut encoder, clear);
                self.pass_3d
                    .draw_texture(&mut pass, view, self.texture_forward.as_ref());
            }
            if let Some(ranges) = draw_ranges {
                self.pass_3d.draw_ao(&mut encoder, ranges);
            }
        }

        if standard {
            let scene_view = if direct {
                scene_output
            } else {
                &self.targets.scene_view
            };
            self.render_standard_scene(&mut encoder, scene_view, draw_ranges, &sprites);
        } else {
            self.render_full_scene(&mut encoder, frame, draw_ranges, &sprites);
        }

        if bloom_enabled {
            self.render_bloom(&mut encoder);
        }

        // Standard already applied the tone map in its scene shaders.
        if !direct {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(if standard {
                    "phi_standard_composite_pass"
                } else {
                    "phi_postprocess_pass"
                }),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: scene_output,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            let post = if fxaa_enabled {
                self.fxaa_post_pipeline
                    .as_ref()
                    .unwrap_or(&self.post_pipeline)
            } else {
                &self.post_pipeline
            };
            rpass.set_pipeline(post);
            rpass.set_bind_group(0, &self.targets.post_bg, &[]);
            if self.target_config.level == RenderLevel::Full {
                rpass.set_bind_group(1, &self.tonemap_bindings.group, &[]);
            }
            rpass.draw(0..3, 0..1);
        }

        self.fxaa.draw(&mut encoder, output_view);

        // Stage 5: Interface shapes and text in sRGB colours, over the tonemapped picture
        let target = UiTarget {
            view: output_view,
            size: (self.targets.width, self.targets.height),
        };
        self.debug_lines
            .render(device, &mut encoder, frame, &target);
        let drawn = self
            .ui_pass
            .render(device, queue, &mut encoder, &frame.ui, fonts, target);
        self.keep_text_error(drawn);

        queue.submit(Some(encoder.finish()));
        Ok(())
    }
}
