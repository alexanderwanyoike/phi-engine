use std::ops::Range;

use bytemuck::{Pod, Zeroable};
use phi_core::Entity;
use phi_render::{draw_order_2d, sort_far_to_near, Camera3DDesc, ParticleFrame};
use phi_scene::{
    LayerMask, ParticleBlend, ParticleDraw, ParticleInstance, ParticleLook, ParticlePlace,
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
    _pad: [u32; 2],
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
        let view = camera.view();
        let mut draws: Vec<_> = particles
            .draws
            .draws
            .iter()
            .zip(&particles.layer_bits)
            .filter_map(|(draw, &layer_bit)| match draw.place {
                ParticlePlace::ThreeD { centre } if camera.layer_mask.includes(layer_bit) => {
                    Some((draw, view.transform_point3(centre).z))
                }
                _ => None,
            })
            .collect();
        draws.sort_by(|(_, a), (_, b)| a.total_cmp(b));
        Self::from_draws(draws)
    }

    /// The draws of 2D emitters on the view layers of `mask`, in the sprite order.
    pub(crate) fn new_2d(particles: &ParticleFrame, mask: LayerMask) -> Self {
        let mut draws: Vec<_> = particles
            .draws
            .draws
            .iter()
            .zip(&particles.layer_bits)
            .filter_map(|(draw, &layer_bit)| match draw.place {
                ParticlePlace::TwoD { z } if mask.includes(layer_bit) => Some((draw, z)),
                _ => None,
            })
            .collect();
        draws.sort_by(|(a, a_z), (b, b_z)| draw_order_2d((*a_z, a.entity), (*b_z, b.entity)));
        Self::from_draws(draws)
    }

    fn from_draws(draws: Vec<(&ParticleDraw, f32)>) -> Self {
        let mut batch = Self::default();
        for (draw, depth) in draws {
            batch.draws.push(ParticleBatchDraw {
                blend: draw.blend,
                look: draw.look,
                instances: draw.instances.clone(),
                depth,
                entity: draw.entity,
            });
            batch.uniforms.push(ParticleDrawUniform {
                emissive: draw.emissive,
                shape: match draw.look {
                    ParticleLook::Shape(shape) => shape.as_u32() as i32,
                    ParticleLook::Image(..) => -1,
                },
                _pad: [0; 2],
            });
        }
        batch
    }

    /// The draws of a texture view. The extract sorts alpha particles for the main camera, so
    /// each alpha draw gets a copy of its particles, sorted for this camera, at the end of
    /// `copies`. The copies go after the frame instances in the instance buffer.
    pub(crate) fn for_texture_view(
        particles: &ParticleFrame,
        camera: &Camera3DDesc,
        copies: &mut Vec<ParticleInstance>,
    ) -> Self {
        let mut batch = Self::new(particles, camera);
        let frame_instances = &particles.draws.instances;
        for draw in &mut batch.draws {
            if draw.blend != ParticleBlend::Alpha {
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
