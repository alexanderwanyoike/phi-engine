use phi_asset::AssetServer;
use phi_core::World;
use phi_scene::{ParticleDraws, ParticleEffect, Particles};

use crate::extract::layer_bit;

/// The particles of the last simulation step.
#[derive(Debug, Clone, Default)]
pub struct ParticleFrame {
    pub draws: ParticleDraws,
    /// The view layer bit of the entity of each draw, in the order of `draws.draws`.
    pub layer_bits: Vec<u32>,
    /// True when an entity uses a loaded effect with an emitter that has soft edges. It does
    /// not change when emitters go on or off the screen, so the depth targets that soft edges
    /// need are not made again.
    pub soft_effects: bool,
}

impl ParticleFrame {
    pub(crate) fn new(world: &World, draws: ParticleDraws) -> Self {
        Self {
            soft_effects: soft_effects(world),
            ..Self::default()
        }
        .with_draws(world, draws)
    }

    pub(crate) fn with_draws(self, world: &World, draws: ParticleDraws) -> Self {
        let layer_bits = draws
            .draws
            .iter()
            .map(|draw| layer_bit(world, draw.entity))
            .collect();
        Self {
            draws,
            layer_bits,
            ..self
        }
    }
}

fn soft_effects(world: &World) -> bool {
    let Some(server) = world.get_resource::<AssetServer>() else {
        return false;
    };
    // Entities often share one effect, so each effect is read once.
    let mut effects: Vec<_> = world
        .query::<Particles>()
        .into_iter()
        .map(|(_, particles)| particles.effect)
        .collect();
    effects.sort_unstable();
    effects.dedup();
    effects.into_iter().any(|handle| {
        server.get::<ParticleEffect>(handle).is_some_and(|effect| {
            effect
                .emitters()
                .iter()
                .any(|emitter| emitter.soft_distance > 0.0)
        })
    })
}
