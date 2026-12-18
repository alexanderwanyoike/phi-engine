use std::ops::Range;

use bytemuck::{Pod, Zeroable};
use phi_render::ParticleFrame;
use phi_scene::{LayerMask, ParticleBlend, ParticleLook, ParticlePlace};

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
    pub(crate) look: ParticleLook,
    pub(crate) instances: Range<u32>,
}

/// The particle draws of one view, with their uniforms in the same order.
#[derive(Debug, Default)]
pub(crate) struct ParticleBatch {
    pub(crate) draws: Vec<ParticleBatchDraw>,
    pub(crate) uniforms: Vec<ParticleDrawUniform>,
}

impl ParticleBatch {
    /// The `add` draws of 3D emitters on the layers of `mask`.
    pub(crate) fn new(particles: &ParticleFrame, mask: LayerMask) -> Self {
        let mut batch = Self::default();
        for (draw, &layer_bit) in particles.draws.draws.iter().zip(&particles.layer_bits) {
            if draw.blend != ParticleBlend::Add
                || !matches!(draw.place, ParticlePlace::ThreeD { .. })
                || !mask.includes(layer_bit)
            {
                continue;
            }
            batch.draws.push(ParticleBatchDraw {
                look: draw.look,
                instances: draw.instances.clone(),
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
