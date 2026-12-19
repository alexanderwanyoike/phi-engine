use std::ops::Range;

use phi_core::Entity;

use super::{ParticleLook, ParticlePlace, ParticleQuadKind};
use crate::ParticleBlend;

/// The live particles of one emitter.
#[derive(Debug, Clone, PartialEq)]
pub struct ParticleDraw {
    pub entity: Entity,
    /// The index of the emitter in its effect file.
    pub emitter: u16,
    pub place: ParticlePlace,
    pub blend: ParticleBlend,
    pub look: ParticleLook,
    pub quad: ParticleQuadKind,
    /// The columns and rows of the flipbook grid of the image.
    pub flipbook: Option<[u32; 2]>,
    pub emissive: f32,
    /// The view depth over which a 3D particle fades in front of an opaque surface. 0 gives
    /// hard edges.
    pub soft_distance: f32,
    /// The instances of the draw in `ParticleDraws::instances`, in spawn order.
    pub instances: Range<u32>,
}
