use phi_render::FrameDesc;
use phi_scene::CameraClear;

use crate::{
    prepared_particles::PreparedParticles,
    sky_pass::{SkyDepth, SkyViewTarget},
};

use super::{HdrPipeline, MeshDrawRange, ParticleBatch, SpriteBatch};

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
        frame: &FrameDesc,
        scene_view: &wgpu::TextureView,
        draw_ranges: Option<&[MeshDrawRange]>,
        particles: &PreparedParticles,
        sprites: &SpriteBatch,
    ) {
        // Godot Compatibility uses an 8-bit forward scene target with tonemapping
        // in the scene fragments. See THIRD_PARTY.md.
        let split = !particles.soft.is_empty();
        let mut rpass = self.begin_3d_pass(encoder, scene_view, !split);
        if let Some(draw_ranges) = draw_ranges {
            self.draw_3d(
                &mut rpass,
                draw_ranges,
                &particles.main,
                Some(&self.tonemap_bindings.group),
            );
        } else if frame.camera_2d.clear == CameraClear::Sky {
            self.pass_3d.draw_sky_2d(
                &mut rpass,
                (self.attachments.samples, SkyDepth::Tested),
                SkyViewTarget::Scene2D,
                Some(&self.tonemap_bindings.group),
            );
        } else {
            // Standard grades the camera color in the scene, just like its other fragments.
            let background = self
                .background_pipeline
                .as_ref()
                .expect("Standard background pipeline");
            rpass.set_pipeline(background.for_samples(self.attachments.samples));
            rpass.set_bind_group(0, &self.camera_2d.group, &[]);
            if self.target_config.level == phi_render::RenderLevel::Standard {
                rpass.set_bind_group(1, &self.tonemap_bindings.group, &[]);
            }
            rpass.draw(0..3, 0..1);
        }
        if !split {
            self.draw_2d(&mut rpass, sprites, &particles.main_2d);
            return;
        }
        drop(rpass);
        let has_2d = !sprites.is_empty();
        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("phi_soft_particle_pass"),
            color_attachments: &[Some(self.attachments.color(
                scene_view,
                wgpu::LoadOp::Load,
                !has_2d,
            ))],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        self.particles.draw_soft(
            &mut rpass,
            &particles.soft,
            Some(&self.tonemap_bindings.group),
        );
        drop(rpass);
        if has_2d {
            // The 2D pass takes the depth target again, so sprites keep their Standard
            // pipelines, which have a depth state.
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("phi_forward_2d_pass"),
                color_attachments: &[Some(self.attachments.color(
                    scene_view,
                    wgpu::LoadOp::Load,
                    true,
                ))],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.attachments.depth,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Load,
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            self.draw_2d(&mut rpass, sprites, &particles.main_2d);
        }
    }

    pub(super) fn render_full_scene(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        frame: &FrameDesc,
        scene_view: &wgpu::TextureView,
        draw_ranges: Option<&[MeshDrawRange]>,
        particles: &PreparedParticles,
        sprites: &SpriteBatch,
    ) {
        let has_3d = draw_ranges.is_some();
        if let Some(draw_ranges) = draw_ranges {
            let mut rpass = self.begin_3d_pass(encoder, scene_view, sprites.is_empty());
            self.draw_3d(&mut rpass, draw_ranges, &particles.main, None);
        }

        // Stage 1B: Instanced Analytical SDF/Sprite Pass (blends over 3D if both active)
        if !has_3d || !sprites.is_empty() {
            let load_op = match frame.camera_2d.clear {
                _ if has_3d => wgpu::LoadOp::Load,
                CameraClear::Sky => wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                CameraClear::Color(clear) => wgpu::LoadOp::Clear(wgpu::Color {
                    r: clear.r as f64,
                    g: clear.g as f64,
                    b: clear.b as f64,
                    a: 1.0,
                }),
            };
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("phi_hdr_2d_pass"),
                color_attachments: &[Some(self.attachments.color(scene_view, load_op, true))],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if !has_3d && frame.camera_2d.clear == CameraClear::Sky {
                self.pass_3d.draw_sky_2d(
                    &mut rpass,
                    (self.attachments.samples, SkyDepth::NoTarget),
                    SkyViewTarget::Scene2D,
                    None,
                );
            }

            self.draw_2d(&mut rpass, sprites, &particles.main_2d);
        }
    }

    /// Draws the meshes, then the transparent meshes and the particles as one far-to-near list.
    fn draw_3d(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        draw_ranges: &[MeshDrawRange],
        particles: &ParticleBatch,
        forward: Option<&wgpu::BindGroup>,
    ) {
        let samples = self.attachments.samples;
        let mut next = 0;
        self.pass_3d
            .draw(rpass, draw_ranges, forward, samples, |rpass, depth| {
                let draws = particles.farther(next, depth);
                next = draws.end;
                self.particles
                    .draw(rpass, particles, draws, forward, samples)
            });
    }

    /// Draws the sprites and the 2D particles as one list in the sprite order.
    fn draw_2d(
        &self,
        rpass: &mut wgpu::RenderPass<'_>,
        sprites: &SpriteBatch,
        particles: &ParticleBatch,
    ) {
        let forward = (self.target_config.level == phi_render::RenderLevel::Standard)
            .then_some(&self.tonemap_bindings.group);
        let samples = self.attachments.samples;
        self.sprites.draw(
            rpass,
            &self.camera_2d.group,
            forward,
            sprites,
            samples,
            &mut |rpass, camera, index| {
                self.particles.draw_2d(
                    rpass,
                    camera,
                    particles,
                    index..index + 1,
                    forward,
                    samples,
                );
            },
        );
    }
}
