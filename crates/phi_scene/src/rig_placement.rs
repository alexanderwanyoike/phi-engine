use std::collections::HashMap;

use phi_core::{Entity, World};

use crate::imported_model_node::ImportedModelNode;
use crate::{descendants, NewRig, PhysicsRig, RigPart};

/// Gives the bones of each rig in `entities` their parts.
pub(crate) fn place_rig_parts(world: &mut World, entities: &[Entity]) {
    for &model in entities {
        let Some(rig) = world.get_component::<PhysicsRig>(model) else {
            continue;
        };
        let rig = rig.file.clone();
        let bones: HashMap<String, Entity> = descendants(world, model)
            .into_iter()
            .filter_map(|entity| {
                let node = world.get_component::<ImportedModelNode>(entity)?;
                let bone = node.bone_name.clone()?;
                (node.model_root == model && node.first_name_match).then_some((bone, entity))
            })
            .collect();
        for part in &rig.parts {
            let bone = *bones
                .get(&part.bone)
                .expect("check_rig found each bone of the rig");
            world.insert_component(bone, rig.part_body());
            world.insert_component(bone, rig.part_collider(part));
            if let Some(joint) = &part.joint {
                world.insert_component(bone, joint.to_joint());
            }
            let mass = part.mass;
            world.insert_component(bone, RigPart { model, mass });
        }
        if !rig.parts.is_empty() {
            world.insert_component(model, NewRig);
        }
    }
}
