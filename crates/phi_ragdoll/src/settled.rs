use phi_core::{Entity, World};
use phi_physics::PhysicsWorld3D;
use phi_scene::{BlendBack, ClipPose, RigPart};

/// `true` when the rig of `model` is limp or powered, and each started part settled in the
/// physics. A game that removes bodies also needs a timer, because a part on a moving lift never
/// sleeps (HLDD 7.6). A script phase takes the physics out of the world, so the caller gives it.
pub fn is_settled(world: &World, physics: &PhysicsWorld3D, model: Entity) -> bool {
    let mut has_started_part = false;
    // Only started parts have a clip pose, so the query is short.
    for (part, _) in world.query::<ClipPose>() {
        let is_of_model = world
            .get_component::<RigPart>(part)
            .is_some_and(|rig_part| rig_part.model == model);
        if !is_of_model {
            continue;
        }
        if world.get_component::<BlendBack>(part).is_some() || !physics.is_settled(part) {
            return false;
        }
        has_started_part = true;
    }
    has_started_part
}
