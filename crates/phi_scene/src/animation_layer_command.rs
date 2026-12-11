use std::collections::BTreeSet;

use phi_core::{Entity, World};

use crate::{
    animation_command::{animator, animator_state},
    descendants,
    imported_model_node::ImportedModelNode,
    AnimationError, AnimationLayer, AnimationTarget, BoneMask, Playback, SceneCommandResult,
    SceneError, SetAnimationLayerArgs,
};

pub(crate) fn set_layer(
    world: &mut World,
    args: SetAnimationLayerArgs,
) -> Result<SceneCommandResult, SceneError> {
    let (entity, current) = animator(world, args.id)?;
    if args.layer.is_empty() {
        return Err(AnimationError::NoLayerName.into());
    }
    if let Some(weight) = args.weight {
        if !(0.0..=1.0).contains(&weight) {
            return Err(AnimationError::InvalidLayerWeight {
                layer: args.layer,
                weight,
            }
            .into());
        }
    }
    let mut next = current.clone();
    let index = next
        .layers
        .iter()
        .position(|layer| layer.name == args.layer);
    let bones = match (args.bones, index) {
        (Some(bones), _) if !bones.is_empty() => Some(bones),
        (None, Some(_)) => None,
        _ => return Err(AnimationError::NoLayerBones(args.layer).into()),
    };
    let mask = bones
        .as_ref()
        .map(|bones| mask(world, entity, &args.layer, bones, &next.model.to_string()))
        .transpose()?;
    let layer = match index {
        Some(index) => &mut next.layers[index],
        None => {
            next.layers.push(AnimationLayer {
                name: args.layer,
                bones: Vec::new(),
                mask: BoneMask::default(),
                weight: 1.0,
                playback: Playback::default(),
            });
            next.layers.last_mut().expect("a layer was just added")
        }
    };
    if let (Some(bones), Some(mask)) = (bones, mask) {
        layer.bones = bones;
        layer.mask = mask;
    }
    if let Some(weight) = args.weight {
        layer.weight = weight;
    }
    world.insert_component(entity, next);
    Ok(SceneCommandResult::Animation(animator_state(
        world, args.id,
    )?))
}

/// Each bone selects the first node of the model with that name in depth-first order, as a bone
/// attachment does. A node of another model under it has another animator, so it stays out.
fn mask(
    world: &World,
    entity: Entity,
    layer: &str,
    bones: &[String],
    model: &str,
) -> Result<BoneMask, AnimationError> {
    let mut paths = BTreeSet::new();
    for bone in bones {
        let node = world
            .query::<ImportedModelNode>()
            .into_iter()
            .find(|(_, node)| {
                node.model_root == entity
                    && node.first_name_match
                    && node.bone_name.as_deref() == Some(bone.as_str())
            })
            .map(|(node, _)| node)
            .ok_or_else(|| AnimationError::UnknownBone {
                layer: layer.to_owned(),
                bone: bone.clone(),
                model: model.to_owned(),
            })?;
        for node in std::iter::once(node).chain(descendants(world, node)) {
            if let Some(target) = world.get_component::<AnimationTarget>(node) {
                if target.animator == entity {
                    paths.insert(target.path);
                }
            }
        }
    }
    Ok(BoneMask::new(paths))
}
