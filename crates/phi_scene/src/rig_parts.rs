use std::collections::HashMap;

use phi_core::{Entity, World};

use crate::imported_model_node::ImportedModelNode;
use crate::{
    descendants, Body, BodyKind, Collider3D, PhysicsRig, PhysicsRigFile, RigPart, RigPartFile,
};

impl PhysicsRigFile {
    pub(crate) fn part_body(&self) -> Body {
        Body {
            kind: BodyKind::Kinematic,
            linear_damping: self.linear_damping,
            angular_damping: self.angular_damping,
            ..Body::default()
        }
    }

    /// The collider keeps the default density, because `RigPart` gives the part its mass.
    pub(crate) fn part_collider(&self, part: &RigPartFile) -> Collider3D {
        Collider3D {
            shape: part.shape.clone(),
            offset: part.offset,
            layers: self.layers.clone(),
            mask: Some(self.mask.clone()),
            ..Collider3D::default()
        }
    }
}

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
            let bone = bones[&part.bone];
            world.insert_component(bone, rig.part_body());
            world.insert_component(bone, rig.part_collider(part));
            if let Some(joint) = &part.joint {
                world.insert_component(bone, joint.to_joint());
            }
            let mass = part.mass;
            world.insert_component(bone, RigPart { model, mass });
        }
    }
}
