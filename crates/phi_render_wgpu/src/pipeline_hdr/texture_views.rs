use phi_core::Color;
use phi_render::{FrameDesc, Msaa, ViewCamera};
use phi_scene::CameraClear;

use crate::pass_3d::PreparedViews;
use crate::prepared_particles::PreparedParticles;
use crate::sky_pass::{SkyDepth, SkyViewTarget};
use crate::sprite_pass::PreparedSprites;
use crate::RenderError;

use super::HdrPipeline;

impl HdrPipeline {
    pub(super) fn draw_texture_views(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        frame: &FrameDesc,
        meshes: Option<&PreparedViews>,
        particles: &PreparedParticles,
        sprites: &PreparedSprites,
    ) -> Result<(), RenderError> {
        for view in &frame.views {
            let target = self.render_textures.get(view.target)?;
            match view.camera {
                ViewCamera::TwoD(camera) => {
                    let forward = self.texture_forward.as_ref();
                    let mut pass = match camera.clear {
                        CameraClear::Sky => {
                            let mut pass = target.begin(encoder, wgpu::Color::BLACK, false);
                            self.pass_3d.draw_sky_2d(
                                &mut pass,
                                (Msaa::Off, SkyDepth::NoTarget),
                                SkyViewTarget::Texture(view.entity),
                                forward,
                            );
                            pass
                        }
                        CameraClear::Color(color) => {
                            target.begin(encoder, clear_color(color), false)
                        }
                    };
                    let batch = &particles.textures_2d[&view.entity];
                    self.sprites.draw_texture(
                        &mut pass,
                        view,
                        forward,
                        &sprites.textures[&view.entity],
                        &mut |pass, camera, index| {
                            self.particles.draw_texture_2d(
                                pass,
                                camera,
                                batch,
                                index..index + 1,
                                forward,
                            );
                        },
                    );
                }
                ViewCamera::ThreeD(camera) => {
                    let Some(prepared) =
                        meshes.and_then(|meshes| meshes.textures.get(&view.entity))
                    else {
                        // A view whose clip plane has no valid projection keeps its last picture.
                        continue;
                    };
                    let clear = match camera.clear {
                        CameraClear::Sky => wgpu::Color::BLACK,
                        CameraClear::Color(color) => clear_color(color),
                    };
                    let mut pass = target.begin(encoder, clear, true);
                    let forward = self.texture_forward.as_ref();
                    let batch = &particles.textures[&view.entity];
                    let mut next = 0;
                    self.pass_3d
                        .draw_texture(&mut pass, prepared, forward, |pass, depth| {
                            let draws = batch.farther(next, depth);
                            next = draws.end;
                            self.particles
                                .draw_texture(pass, view.entity, batch, draws, forward)
                        });
                }
            }
        }
        Ok(())
    }
}

fn clear_color(color: Color) -> wgpu::Color {
    wgpu::Color {
        r: color.r as f64,
        g: color.g as f64,
        b: color.b as f64,
        a: color.a as f64,
    }
}
