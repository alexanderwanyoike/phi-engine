use phi_core::{Entity, World};
use phi_physics::PhysicsWorld3D;
use phi_scene::{BlendBack, ClipPose, RigPart};

/// `true` when the rig of `model` is limp or powered, and each started part settled in the
/// physics. A game that removes bodies also needs a timer, because a part on a moving lift never
/// sleeps (HLDD 7.6).
pub fn is_settled(world: &World, model: Entity) -> bool {
    let Some(physics) = world.get_resource::<PhysicsWorld3D>() else {
        return false;
    };
    let started: Vec<Entity> = world
        .query::<RigPart>()
        .into_iter()
        .filter(|(part, rig_part)| {
            rig_part.model == model && world.get_component::<ClipPose>(*part).is_some()
        })
        .map(|(part, _)| part)
        .collect();
    !started.is_empty()
        && started.iter().all(|&part| {
            world.get_component::<BlendBack>(part).is_none() && physics.is_settled(part)
        })
}
