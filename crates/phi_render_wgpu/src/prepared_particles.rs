use std::collections::HashMap;

use phi_core::Entity;
use phi_render::{FrameDesc, ViewCamera};
use phi_scene::ParticleInstance;

use crate::particle_batch::{ParticleBatch, DRAW_STRIDE};
use crate::soft_edges::SoftEdges;

/// The particle batches of the main view, 3D and 2D, and of each texture view. All batches
/// share one uniform buffer, and each batch starts at its own slot in it.
#[derive(Debug, Default)]
pub(crate) struct PreparedParticles {
    pub(crate) main: ParticleBatch,
    /// The main 3D draws with soft edges, when Standard draws them in the soft pass.
    pub(crate) soft: ParticleBatch,
    /// The 2D draws of the main view, in the sprite order.
    pub(crate) main_2d: ParticleBatch,
    /// The batches of the 3D texture views.
    pub(crate) textures: HashMap<Entity, ParticleBatch>,
    /// The batches of the 2D texture views. One entity can have a 3D and a 2D texture camera,
    /// so the 2D batches have their own map.
    pub(crate) textures_2d: HashMap<Entity, ParticleBatch>,
    /// The alpha particles of the texture views, sorted for each view. They go after the frame
    /// instances in the instance buffer.
    pub(crate) copies: Vec<ParticleInstance>,
}

impl PreparedParticles {
    /// `soft_edges` tells where the main view reads the depth of its opaque scene. Texture views
    /// have hard edges.
    pub(crate) fn new(frame: &FrameDesc, soft_edges: SoftEdges) -> Self {
        let camera = &frame.camera_3d;
        let main = ParticleBatch::new(&frame.particles, camera);
        let (main, soft) = match soft_edges {
            SoftEdges::Off => (main, ParticleBatch::default()),
            SoftEdges::InScenePass => (main.with_soft_depth(camera), ParticleBatch::default()),
            SoftEdges::SoftPass => {
                let (hard, soft) = main.split_soft();
                (hard, soft.with_soft_depth(camera))
            }
        };
        let mut prepared = Self {
            main,
            soft,
            main_2d: ParticleBatch::new_2d(&frame.particles, frame.camera_2d.layer_mask),
            textures: HashMap::new(),
            textures_2d: HashMap::new(),
            copies: Vec::new(),
        };
        prepared.soft.first_slot = prepared.main.uniforms.len();
        prepared.main_2d.first_slot = prepared.soft.first_slot + prepared.soft.uniforms.len();
        let mut slot = prepared.main_2d.first_slot + prepared.main_2d.uniforms.len();
        for view in &frame.views {
            let (mut batch, map) = match view.camera {
                ViewCamera::TwoD(camera) => (
                    ParticleBatch::new_2d(&frame.particles, camera.layer_mask),
                    &mut prepared.textures_2d,
                ),
                ViewCamera::ThreeD(camera) => (
                    ParticleBatch::for_texture_view(
                        &frame.particles,
                        &camera.camera,
                        &mut prepared.copies,
                    ),
                    &mut prepared.textures,
                ),
            };
            batch.first_slot = slot;
            slot += batch.uniforms.len();
            map.insert(view.entity, batch);
        }
        prepared
    }

    pub(crate) fn batches(&self) -> impl Iterator<Item = &ParticleBatch> {
        [&self.main, &self.soft, &self.main_2d]
            .into_iter()
            .chain(self.textures.values())
            .chain(self.textures_2d.values())
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.batches().all(ParticleBatch::is_empty)
    }

    /// The uniforms of all batches, each batch at its first slot.
    pub(crate) fn uniform_bytes(&self) -> Vec<u8> {
        let slots: usize = self.batches().map(|batch| batch.uniforms.len()).sum();
        let mut bytes = vec![0; slots * DRAW_STRIDE];
        for batch in self.batches() {
            let start = batch.first_slot * DRAW_STRIDE;
            let uniforms = batch.uniform_bytes();
            bytes[start..start + uniforms.len()].copy_from_slice(&uniforms);
        }
        bytes
    }
}
