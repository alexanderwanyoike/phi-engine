use phi_render::FrameDesc;

use super::{HdrPipeline, MeshDrawRange};

impl HdrPipeline {
    fn begin_3d_pass<'a>(
        &self,
        encoder: &'a mut wgpu::CommandEncoder,
        scene_view: &wgpu::TextureView,
    ) -> wgpu::RenderPass<'a> {
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("phi_forward_scene_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: scene_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &self.targets.depth_view,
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
        let mut rpass = self.begin_3d_pass(encoder, scene_view);
        if let Some(draw_ranges) = draw_ranges {
            self.pass_3d
                .draw(&mut rpass, draw_ranges, self.forward_bg.as_ref());
        } else {
            // Standard grades the camera color in the scene, just like its other fragments.
            let background = self
                .background_pipeline
                .as_ref()
                .expect("Standard background pipeline");
            rpass.set_pipeline(background);
            rpass.set_bind_group(0, &self.cam_bg, &[]);
            if let Some(bg) = &self.forward_bg {
                rpass.set_bind_group(1, bg, &[]);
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
            let mut rpass = self.begin_3d_pass(encoder, &self.targets.scene_view);
            self.pass_3d.draw(&mut rpass, draw_ranges, None);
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
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.targets.scene_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: load_op,
                        store: wgpu::StoreOp::Store,
                    },
                })],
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
            rpass.set_pipeline(&self.sprite_pipeline);
            rpass.set_bind_group(0, &self.cam_bg, &[]);
            if let Some(bg) = &self.forward_bg {
                rpass.set_bind_group(1, bg, &[]);
            }
            rpass.set_vertex_buffer(0, self.instance_buf.slice(..));
            rpass.draw(0..6, 0..instance_count);
        }
    }
}
