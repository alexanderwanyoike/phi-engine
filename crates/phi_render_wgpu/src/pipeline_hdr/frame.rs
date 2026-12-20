use phi_render::{Camera2DDesc, FrameDesc, Msaa, RenderLevel, ViewCamera, BLOOM_FILTER_RADIUS};
use phi_scene::CameraClear;
use phi_ui::UiFonts;

use crate::{
    frame_textures::FrameTextures, soft_edges::SoftEdges, ui_draw_set::UiDrawSet,
    ui_target::UiTarget, RenderError,
};

use super::{BloomParams, HdrPipeline, PostProcessUniform, SceneAttachments, HDR_BLOOM_SUM_LIMIT};

impl HdrPipeline {
    /// Draws the frame with the selected GPU level and the interface into `output_view`.
    /// The interface pass draws only shapes when the fonts are absent.
    pub fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        frame: &FrameDesc,
        mut fonts: Option<&mut UiFonts>,
        output_view: &wgpu::TextureView,
    ) -> Result<(), RenderError> {
        self.textures.prepare(&frame.assets.images);
        let samples = frame.graphics.msaa.effective(self.msaa4_available);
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
        #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
        let (has_effects, sample_depth, prepass) = {
            self.screen.prepare(
                device,
                queue,
                frame,
                self.target_config,
                (self.output_size, scene_output_format),
                samples,
            );
            self.screen
                .upload_images(device, queue, frame, &mut self.textures)?;
            (
                self.screen.active(),
                self.screen.sample_depth,
                self.screen.prepass,
            )
        };
        #[cfg(not(any(target_arch = "wasm32", feature = "shader-composer")))]
        let (has_effects, sample_depth, prepass) = (false, false, false);
        // The key is a loaded soft effect, not a visible soft draw, so the depth targets stay
        // when soft emitters go on or off the screen.
        let soft_edges = soft_edges(
            self.target_config.level,
            samples,
            frame.particles.soft_effects,
        );
        if standard && samples != Msaa::Off {
            self.particles
                .warn_hard_edges(&frame.particles.soft_effect_paths);
        }
        let prepass = prepass || soft_edges == SoftEdges::InScenePass;
        let sample_depth = sample_depth || soft_edges == SoftEdges::SoftPass;
        if let Some(ao) = &mut self.pass_3d.ao {
            ao.screen_reads = prepass;
        }
        if self.attachments.samples != samples || self.attachments.sample_depth != sample_depth {
            self.attachments = SceneAttachments::new(
                device,
                (self.targets.width, self.targets.height),
                self.target_config.format,
                samples,
                sample_depth,
            );
        }
        let direct = standard
            && !bloom_enabled
            && !has_effects
            && self.target_config.format == scene_output_format;

        self.camera_2d.write(
            queue,
            &Camera2DDesc {
                half_height: camera.half_height.max(0.5),
                ..*camera
            },
            (self.targets.width, self.targets.height),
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
        self.texture_feedback.report_skips(frame);
        let mut textures = FrameTextures {
            images: &mut self.textures,
            targets: &self.render_textures,
            feedback: &mut self.texture_feedback,
            #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
            encoder: &mut encoder,
        };
        let particles = self
            .particles
            .prepare(device, queue, frame, &mut textures, soft_edges)?;
        let sprites = self
            .sprites
            .prepare(device, queue, frame, &mut textures, &particles)?;
        self.ui_pass
            .prepare_images(device, queue, frame, &mut textures)?;
        #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
        self.pass_3d.prepare_game_materials(device, frame);
        self.pass_3d.retain_texture_views(&frame.views);
        let has_3d_view = frame
            .views
            .iter()
            .any(|view| matches!(view.camera, ViewCamera::ThreeD(_)));
        let main_3d =
            !frame.meshes.is_empty() || !particles.main.is_empty() || !particles.soft.is_empty();
        let sky_2d = !main_3d && frame.camera_2d.clear == CameraClear::Sky;
        let sky_2d_views = frame.views.iter().any(|view| {
            matches!(view.camera, ViewCamera::TwoD(_)) && view.camera.clear() == CameraClear::Sky
        });
        let size = (self.targets.width, self.targets.height);
        if main_3d || has_3d_view || prepass || sky_2d || sky_2d_views {
            self.pass_3d
                .prepare_sky(device, queue, frame, size, &mut textures);
        }
        for view in &frame.views {
            if let ViewCamera::TwoD(camera) = &view.camera {
                if camera.clear == CameraClear::Sky {
                    let (width, height) = self.render_textures.get(view.target)?.size();
                    let aspect = width as f32 / height as f32;
                    self.pass_3d.prepare_sky_2d(
                        device,
                        queue,
                        view.entity,
                        (camera, aspect),
                        frame,
                    );
                }
            }
        }
        let prepared = (main_3d || has_3d_view || prepass)
            .then(|| {
                self.pass_3d
                    .prepare(device, queue, frame, size, &mut textures)
            })
            .transpose()?;
        let draw_ranges = prepared
            .as_ref()
            .filter(|_| main_3d)
            .map(|views| views.main.as_slice());
        self.particles
            .bind_texture_views(device, &self.pass_3d, &particles);
        let depth = match soft_edges {
            SoftEdges::Off => None,
            SoftEdges::InScenePass => self.pass_3d.ao.as_ref().and_then(|ao| ao.depth_view()),
            SoftEdges::SoftPass => Some(&self.attachments.depth),
        };
        self.particles.bind_soft_depth(device, depth);
        if let Some(views) = &prepared {
            self.pass_3d.draw_shadow(&mut encoder, &views.main);
            self.pass_3d.update_sky_light(&mut encoder);
        }
        self.draw_texture_views(&mut encoder, frame, prepared.as_ref(), &particles, &sprites)?;
        if prepass || draw_ranges.is_some() {
            self.pass_3d
                .draw_ao(&mut encoder, draw_ranges.unwrap_or_default());
        }
        let scene_view = if direct {
            scene_output
        } else {
            &self.targets.scene_view
        };
        // The screen effects before the tone map write their result back into this picture.
        let scene_picture = scene_view;
        #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
        let scene_view = self
            .screen
            .input(phi_scene::ScreenStage::BeforeTonemap, scene_view);
        if standard {
            self.render_standard_scene(
                &mut encoder,
                frame,
                scene_view,
                draw_ranges,
                &particles,
                &sprites.main,
            );
        } else {
            self.render_full_scene(
                &mut encoder,
                frame,
                scene_view,
                draw_ranges,
                &particles,
                &sprites.main,
            );
        }
        #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
        let context = {
            let views = self.pass_3d.ao.as_ref().and_then(|ao| ao.screen_views());
            let context = super::screen::ScreenContext {
                device,
                images: &self.textures,
                targets: &self.render_textures,
                depth: views
                    .map(|v| v.0)
                    .or_else(|| sample_depth.then_some(&self.attachments.depth)),
                normals: views.map(|v| v.1),
            };
            self.screen.draw(
                &mut encoder,
                phi_scene::ScreenStage::BeforeTonemap,
                &context,
                &self.targets.scene_view,
            )?;
            context
        };
        let scene_target = UiTarget {
            view: scene_picture,
            size: (self.targets.width, self.targets.height),
            site: self.ui_scene_site,
            format: self.target_config.format,
        };
        let bloom_layers_drawn = self.ui_pass.render(
            device,
            queue,
            &mut encoder,
            &UiDrawSet::bloom_layers(&frame.ui),
            fonts.as_deref_mut(),
            scene_target,
        );
        let emissive_drawn = self.ui_emissive.render(
            device,
            queue,
            &mut encoder,
            &mut self.ui_pass,
            &frame.ui,
            fonts.as_deref_mut(),
            scene_picture,
            (self.targets.width, self.targets.height),
        );
        if bloom_enabled {
            self.render_bloom(&mut encoder);
        }

        // Standard already applied the tone map in its scene shaders.
        if !direct {
            #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
            let scene_output = self
                .screen
                .input(phi_scene::ScreenStage::AfterTonemap, scene_output);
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

        #[cfg(any(target_arch = "wasm32", feature = "shader-composer"))]
        self.screen.draw(
            &mut encoder,
            phi_scene::ScreenStage::AfterTonemap,
            &context,
            scene_output,
        )?;
        self.fxaa.draw(&mut encoder, output_view);

        // Stage 5: Interface shapes and text in sRGB colours, over the tonemapped picture
        let target = UiTarget {
            view: output_view,
            size: (self.targets.width, self.targets.height),
            site: self.ui_pass.output_site(),
            format: self.output_format,
        };
        self.debug_lines
            .render(device, &mut encoder, frame, &target);
        let drawn = self.ui_pass.render(
            device,
            queue,
            &mut encoder,
            &UiDrawSet::picture_layers(&frame.ui),
            fonts,
            target,
        );
        self.keep_text_error(bloom_layers_drawn.and(emissive_drawn).and(drawn));

        queue.submit(Some(encoder.finish()));
        Ok(())
    }
}

/// Standard has no frame depth with MSAA, and Basic draws on the CPU.
fn soft_edges(level: RenderLevel, samples: Msaa, soft_effects: bool) -> SoftEdges {
    match level {
        _ if !soft_effects => SoftEdges::Off,
        RenderLevel::Full => SoftEdges::InScenePass,
        RenderLevel::Standard if samples == Msaa::Off => SoftEdges::SoftPass,
        _ => SoftEdges::Off,
    }
}
