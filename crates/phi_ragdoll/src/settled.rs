use phi_core::{Entity, World};
use phi_physics::PhysicsWorld3D;
use phi_scene::{rig_part_bones, BlendBack, ClipPose};

/// `true` when the rig of `model` is limp or powered, and each started part settled in the
/// physics. A game that removes bodies also needs a timer, because a part on a moving lift never
/// sleeps (HLDD 7.6). A script phase takes the physics out of the world, so the caller gives it.
pub fn is_settled(world: &World, physics: &PhysicsWorld3D, model: Entity) -> bool {
    let mut has_started_part = false;
    // The clip pose of a part marks a started part. A query of all clip poses also finds the free
    // bones of the cloth of each model, so the check walks the parts of this model.
    for (part, _) in rig_part_bones(world, model) {
        if world.get_component::<ClipPose>(part).is_none() {
            continue;
        }
        if world.get_component::<BlendBack>(part).is_some() || !physics.is_settled(part) {
            return false;
        }
        has_started_part = true;
    }
    has_started_part
}
