use std::collections::HashMap;

use phi_core::{Entity, World};

use crate::imported_model_node::ImportedModelNode;
use crate::{
    descendants, rest_transform, ClipPose, NewRig, PhysicsRig, RigCloth, RigClothPiece, RigPart,
};

/// Gives the bones of each rig in `entities` their parts, and the model root its cloth.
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
        if rig.cloth.is_empty() {
            continue;
        }
        let pieces: Vec<RigClothPiece> = rig
            .cloth
            .iter()
            .map(|file| RigClothPiece {
                file: file.clone(),
                bones: file
                    .bones
                    .iter()
                    .map(|bone| {
                        *bones
                            .get(bone)
                            .expect("check_rig found each bone of the rig")
                    })
                    .collect(),
            })
            .collect();
        for piece in &pieces {
            // The animation then writes the clip pose of a free bone into its `ClipPose`, and the
            // cloth moves the bone.
            for &bone in &piece.bones[piece.pinned_bones()..] {
                let rest =
                    rest_transform(world, bone).expect("a bone of a placed model has a pose");
                world.insert_component(bone, ClipPose(rest));
            }
        }
        world.insert_component(model, RigCloth { pieces });
    }
}
