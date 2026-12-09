use phi_render::FrameDesc;

use super::{HdrPipeline, MeshDrawRange};

impl HdrPipeline {
    fn begin_3d_pass<'a>(
        &self,
        encoder: &'a mut wgpu::CommandEncoder,
        scene_view: &wgpu::TextureView,
        last_scene_pass: bool,
    ) -> wgpu::RenderPass<'a> {
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("phi_forward_scene_pass"),
            color_attachments: &[Some(self.attachments.color(
                scene_view,
                wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                last_scene_pass,
            ))],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.attachments.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        })
    }

    pub(super) fn render_standard_scene(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        scene_view: &wgpu::TextureView,
        draw_ranges: Option<&[MeshDrawRange]>,
        instance_count: u32,
    ) {
        // Godot Compatibility uses an 8-bit forward scene target with tonemapping
        // in the scene fragments. See THIRD_PARTY.md.
        let mut rpass = self.begin_3d_pass(encoder, scene_view, true);
        if let Some(draw_ranges) = draw_ranges {
            self.pass_3d.draw(
                &mut rpass,
                draw_ranges,
                Some(&self.tonemap_bindings.group),
                self.attachments.samples,
            );
        } else {
            // Standard grades the camera color in the scene, just like its other fragments.
            let background = self
                .background_pipeline
                .as_ref()
                .expect("Standard background pipeline");
            rpass.set_pipeline(background.for_samples(self.attachments.samples));
            rpass.set_bind_group(0, &self.cam_bg, &[]);
            if self.target_config.level == phi_render::RenderLevel::Standard {
                rpass.set_bind_group(1, &self.tonemap_bindings.group, &[]);
            }
            rpass.draw(0..3, 0..1);
        }
        self.draw_2d(&mut rpass, instance_count);
    }

    pub(super) fn render_full_scene(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        frame: &FrameDesc,
        draw_ranges: Option<&[MeshDrawRange]>,
        instance_count: u32,
    ) {
        let has_3d = draw_ranges.is_some();
        if let Some(draw_ranges) = draw_ranges {
            let mut rpass =
                self.begin_3d_pass(encoder, &self.targets.scene_view, instance_count == 0);
            self.pass_3d
                .draw(&mut rpass, draw_ranges, None, self.attachments.samples);
        }

        // Stage 1B: Instanced Analytical SDF/Sprite Pass (blends over 3D if both active)
        if !has_3d || instance_count != 0 {
            let load_op = if has_3d {
                wgpu::LoadOp::Load
            } else {
                let clear = frame.camera_2d.clear_color;
                wgpu::LoadOp::Clear(wgpu::Color {
                    r: clear.r as f64,
                    g: clear.g as f64,
                    b: clear.b as f64,
                    a: 1.0,
                })
            };
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("phi_hdr_2d_pass"),
                color_attachments: &[Some(self.attachments.color(
                    &self.targets.scene_view,
                    load_op,
                    true,
                ))],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            self.draw_2d(&mut rpass, instance_count);
        }
    }

    fn draw_2d(&self, rpass: &mut wgpu::RenderPass<'_>, instance_count: u32) {
        if instance_count != 0 {
            rpass.set_pipeline(self.sprite_pipeline.for_samples(self.attachments.samples));
            rpass.set_bind_group(0, &self.cam_bg, &[]);
            if self.target_config.level == phi_render::RenderLevel::Standard {
                rpass.set_bind_group(1, &self.tonemap_bindings.group, &[]);
            }
            rpass.set_vertex_buffer(0, self.instance_buf.slice(..));
            rpass.draw(0..6, 0..instance_count);
        }
    }
}
