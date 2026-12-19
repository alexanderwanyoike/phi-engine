use std::ops::Range;

use bytemuck::{Pod, Zeroable};
use phi_core::{Entity, Vec3};
use phi_render::{sort_far_to_near, Camera3DDesc, ParticleFrame};
use phi_scene::{
    LayerMask, ParticleBlend, ParticleDraw, ParticleInstance, ParticleLook, ParticleQuadKind,
};

/// Each draw uniform starts at a multiple of this offset. It is the WebGL2
/// `min_uniform_buffer_offset_alignment`.
pub(crate) const DRAW_STRIDE: usize = 256;

/// The uniform of one particle draw, in group 3 at a dynamic offset.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub(crate) struct ParticleDrawUniform {
    emissive: f32,
    /// The `Shape2D` index, or -1 for an image.
    shape: i32,
    /// The columns and rows of the flipbook grid, or 1 by 1 with no flipbook.
    grid: [f32; 2],
    /// The `QUAD_` value of the `ParticleQuadKind` in `particle_look.wesl`.
    kind: u32,
    /// WGSL puts the next `vec4` at the next multiple of 16 bytes.
    _pad: [u32; 3],
    /// The X and Y axes of a flat draw, in world space.
    flat_x: [f32; 4],
    flat_y: [f32; 4],
    /// The `soft_distance` of the draw and the near and far planes of the camera. A distance
    /// of 0 gives hard edges.
    soft: [f32; 4],
}

/// One instanced draw over the instances of one emitter.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ParticleBatchDraw {
    pub(crate) blend: ParticleBlend,
    pub(crate) look: ParticleLook,
    pub(crate) instances: Range<u32>,
    /// In 3D, the view depth of the emitter centre. The view looks along -z, so a lower depth
    /// is farther from the camera. In 2D, the `z` of the entity.
    pub(crate) depth: f32,
    pub(crate) entity: Entity,
    /// A ribbon joins its instances in order, one segment for each pair of points.
    pub(crate) ribbon: bool,
    pub(crate) soft_distance: f32,
}

/// The particle draws of one view, with their uniforms in the same order. 3D draws go far to
/// near, and 2D draws go in the sprite order.
#[derive(Debug, Default)]
pub(crate) struct ParticleBatch {
    pub(crate) draws: Vec<ParticleBatchDraw>,
    pub(crate) uniforms: Vec<ParticleDrawUniform>,
    /// The uniform slot of the first draw, in the buffer that all views share.
    pub(crate) first_slot: usize,
}

impl ParticleBatch {
    /// The draws of 3D emitters on the view layers of the camera.
    pub(crate) fn new(particles: &ParticleFrame, camera: &Camera3DDesc) -> Self {
        Self::from_draws(particles.draws_3d(camera))
    }

    /// The draws of 2D emitters on the view layers of `mask`, in the sprite order.
    pub(crate) fn new_2d(particles: &ParticleFrame, mask: LayerMask) -> Self {
        Self::from_draws(particles.draws_2d(mask))
    }

    fn from_draws(draws: Vec<(&ParticleDraw, f32)>) -> Self {
        let mut batch = Self::default();
        for (draw, depth) in draws {
            let (kind, flat_x, flat_y) = match draw.quad {
                ParticleQuadKind::Billboard | ParticleQuadKind::Ribbon => {
                    (0, Vec3::ZERO, Vec3::ZERO)
                }
                ParticleQuadKind::Velocity => (1, Vec3::ZERO, Vec3::ZERO),
                ParticleQuadKind::Flat { x, y } => (2, x, y),
            };
            batch.draws.push(ParticleBatchDraw {
                blend: draw.blend,
                look: draw.look,
                instances: draw.instances.clone(),
                depth,
                entity: draw.entity,
                ribbon: draw.quad == ParticleQuadKind::Ribbon,
                soft_distance: draw.soft_distance,
            });
            batch.uniforms.push(ParticleDrawUniform {
                emissive: draw.emissive,
                shape: match draw.look {
                    ParticleLook::Shape(shape) => shape.as_u32() as i32,
                    ParticleLook::Image(..) => -1,
                },
                grid: draw
                    .flipbook
                    .map_or([1.0; 2], |grid| grid.map(|cells| cells as f32)),
                kind,
                _pad: [0; 3],
                flat_x: flat_x.extend(0.0).to_array(),
                flat_y: flat_y.extend(0.0).to_array(),
                soft: [0.0; 4],
            });
        }
        batch
    }

    /// Splits the batch into the draws with hard edges and the draws with soft edges, each in
    /// the order of the batch.
    pub(crate) fn split_soft(self) -> (Self, Self) {
        let (mut hard, mut soft) = (Self::default(), Self::default());
        for (draw, uniform) in self.draws.into_iter().zip(self.uniforms) {
            let batch = if draw.soft_distance > 0.0 {
                &mut soft
            } else {
                &mut hard
            };
            batch.draws.push(draw);
            batch.uniforms.push(uniform);
        }
        (hard, soft)
    }

    /// Gives the soft draws their fade, for a view with the depth of its opaque scene.
    pub(crate) fn with_soft_depth(mut self, camera: &Camera3DDesc) -> Self {
        for (draw, uniform) in self.draws.iter().zip(&mut self.uniforms) {
            uniform.soft = [draw.soft_distance, camera.near, camera.far, 0.0];
        }
        self
    }

    /// The draws of a texture view. The extract sorts alpha particles for the main camera, so
    /// each alpha draw of quads gets a copy of its particles, sorted for this camera, at the end
    /// of `copies`. The copies go after the frame instances in the instance buffer.
    pub(crate) fn for_texture_view(
        particles: &ParticleFrame,
        camera: &Camera3DDesc,
        copies: &mut Vec<ParticleInstance>,
    ) -> Self {
        let mut batch = Self::new(particles, camera);
        let frame_instances = &particles.draws.instances;
        for draw in &mut batch.draws {
            if draw.blend != ParticleBlend::Alpha || draw.ribbon {
                continue;
            }
            let start = copies.len();
            copies.extend_from_slice(
                &frame_instances[draw.instances.start as usize..draw.instances.end as usize],
            );
            sort_far_to_near(&mut copies[start..], camera);
            let first = (frame_instances.len() + start) as u32;
            draw.instances = first..first + (copies.len() - start) as u32;
        }
        batch
    }

    /// The draws from `start` on that are farther than `depth`.
    pub(crate) fn farther(&self, start: usize, depth: f32) -> Range<usize> {
        let count = self.draws[start..]
            .iter()
            .take_while(|draw| draw.depth < depth)
            .count();
        start..start + count
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.draws.is_empty()
    }

    /// The uniforms, each at the start of its `DRAW_STRIDE` slot.
    pub(crate) fn uniform_bytes(&self) -> Vec<u8> {
        let mut bytes = vec![0; self.uniforms.len() * DRAW_STRIDE];
        for (slot, uniform) in bytes.chunks_exact_mut(DRAW_STRIDE).zip(&self.uniforms) {
            slot[..size_of::<ParticleDrawUniform>()].copy_from_slice(bytemuck::bytes_of(uniform));
        }
        bytes
    }
}
