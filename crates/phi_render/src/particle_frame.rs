use phi_asset::{AssetPath, AssetServer};
use phi_core::{Entity, World};
use phi_scene::{
    LayerMask, ParticleBlend, ParticleDraw, ParticleDraws, ParticleEffect, ParticleInstance,
    ParticlePlace, ParticleQuadKind, Particles,
};

use crate::extract::layer_bit;
use crate::{draw_order_2d, Camera3DDesc, Msaa};

/// The particles of the last simulation step.
#[derive(Debug, Clone, Default)]
pub struct ParticleFrame {
    pub draws: ParticleDraws,
    /// The view layer bit of the entity of each draw, in the order of `draws.draws`. A draw of a
    /// hidden tree has the bit 0, which is on no mask, so a capture can show it again later.
    pub layer_bits: Vec<u32>,
    /// True when an entity uses a loaded effect with an emitter that has soft edges. It does
    /// not change when emitters go on or off the screen, so the depth targets that soft edges
    /// need are not made again.
    pub soft_effects: bool,
    /// The sorted paths of those effects, only when the frame asks for MSAA, because only the
    /// warning for Standard with MSAA reads them.
    pub soft_effect_paths: Vec<AssetPath>,
}

impl ParticleFrame {
    pub(crate) fn new(
        world: &World,
        draws: ParticleDraws,
        camera: &Camera3DDesc,
        msaa: Msaa,
        visible: fn(&World, Entity) -> bool,
    ) -> Self {
        let (soft_effects, soft_effect_paths) = soft_effects(world, msaa != Msaa::Off);
        Self {
            soft_effects,
            soft_effect_paths,
            ..Self::default()
        }
        .with_draws(world, draws, camera, visible)
    }

    pub(crate) fn with_draws(
        self,
        world: &World,
        mut draws: ParticleDraws,
        camera: &Camera3DDesc,
        visible: fn(&World, Entity) -> bool,
    ) -> Self {
        sort_alpha_far_to_near(&mut draws, camera);
        Self { draws, ..self }.with_layer_bits(world, visible)
    }

    /// Reads the view layer and the visibility of each draw from the world again.
    pub(crate) fn with_layer_bits(
        self,
        world: &World,
        visible: fn(&World, Entity) -> bool,
    ) -> Self {
        let layer_bits = self
            .draws
            .draws
            .iter()
            .map(|draw| match visible(world, draw.entity) {
                true => layer_bit(world, draw.entity),
                false => 0,
            })
            .collect();
        Self { layer_bits, ..self }
    }

    /// The 3D draws on the view layers of the camera with the view depth of their emitter
    /// centre, far to near. The view looks along -z, so a lower depth is farther. The sort is
    /// stable, so draws at one depth keep their order.
    pub fn draws_3d(&self, camera: &Camera3DDesc) -> Vec<(&ParticleDraw, f32)> {
        let view = camera.view();
        let mut draws: Vec<_> = self
            .draws
            .draws
            .iter()
            .zip(&self.layer_bits)
            .filter_map(|(draw, &layer_bit)| match draw.place {
                ParticlePlace::ThreeD { centre } if camera.layer_mask.includes(layer_bit) => {
                    Some((draw, view.transform_point3(centre).z))
                }
                _ => None,
            })
            .collect();
        draws.sort_by(|(_, a), (_, b)| a.total_cmp(b));
        draws
    }

    /// The 2D draws on the view layers of `mask` with their `z`, in the sprite order
    /// (`draw_order_2d`). The sort is stable, so the emitters of one entity keep their order.
    pub fn draws_2d(&self, mask: LayerMask) -> Vec<(&ParticleDraw, f32)> {
        let mut draws: Vec<_> = self
            .draws
            .draws
            .iter()
            .zip(&self.layer_bits)
            .filter_map(|(draw, &layer_bit)| match draw.place {
                ParticlePlace::TwoD { z } if mask.includes(layer_bit) => Some((draw, z)),
                _ => None,
            })
            .collect();
        draws.sort_by(|(a, a_z), (b, b_z)| draw_order_2d((*a_z, a.entity), (*b_z, b.entity)));
        draws
    }
}

/// Sorts the instances of each `Alpha` 3D draw by view depth. `Add` draws give the same image
/// in each order, and 2D draws keep the spawn order.
fn sort_alpha_far_to_near(draws: &mut ParticleDraws, camera: &Camera3DDesc) {
    for draw in &draws.draws {
        if sorts_by_depth(draw) {
            let range = draw.instances.start as usize..draw.instances.end as usize;
            sort_far_to_near(&mut draws.instances[range], camera);
        }
    }
}

/// True for an `Alpha` 3D draw of quads. A ribbon joins its points in spawn order, so its
/// points keep that order.
fn sorts_by_depth(draw: &ParticleDraw) -> bool {
    draw.blend == ParticleBlend::Alpha
        && matches!(draw.place, ParticlePlace::ThreeD { .. })
        && draw.quad != ParticleQuadKind::Ribbon
}

/// Sorts particles far to near along the view axis of the camera, as Godot 4
/// `DRAW_ORDER_VIEW_DEPTH` in `cpu_particles_3d.cpp` (MIT, see THIRD_PARTY.md). The sort is
/// stable, so particles at one depth keep their order.
pub fn sort_far_to_near(instances: &mut [ParticleInstance], camera: &Camera3DDesc) {
    let view = camera.view();
    let depth = |instance: &ParticleInstance| {
        let [x, y, z, _] = instance.position_size;
        view.transform_point3(phi_core::Vec3::new(x, y, z)).z
    };
    // The view looks along -z, so the farthest particle has the lowest z.
    instances.sort_by(|a, b| depth(a).total_cmp(&depth(b)));
}

/// Tells if an entity uses a loaded soft effect, and gives the paths of those effects when
/// `with_paths` is true.
fn soft_effects(world: &World, with_paths: bool) -> (bool, Vec<AssetPath>) {
    let Some(server) = world.get_resource::<AssetServer>() else {
        return (false, Vec::new());
    };
    // Entities often share one effect, so each effect is read once.
    let mut effects: Vec<_> = world
        .query::<Particles>()
        .into_iter()
        .map(|(_, particles)| particles.effect)
        .collect();
    effects.sort_unstable();
    effects.dedup();
    effects.retain(|&handle| {
        server.get::<ParticleEffect>(handle).is_some_and(|effect| {
            effect
                .emitters()
                .iter()
                .any(|emitter| emitter.soft_distance > 0.0)
        })
    });
    if !with_paths {
        return (!effects.is_empty(), Vec::new());
    }
    let mut paths: Vec<_> = effects
        .iter()
        .filter_map(|&handle| server.path(handle).cloned())
        .collect();
    paths.sort_unstable();
    (!effects.is_empty(), paths)
}
