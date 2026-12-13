use std::collections::BTreeSet;

use phi_core::{Entity, World};

use crate::{
    animation_command::{animator, layer_index, state_of},
    descendants,
    imported_model_node::ImportedModelNode,
    AnimationError, AnimationLayer, AnimationTarget, BoneMask, Playback, SceneCommandResult,
    SceneError, SetAnimationLayerArgs, StopAnimationArgs,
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
    let model = next.model.to_string();
    let with_mask = |bones: Vec<String>| {
        if bones.is_empty() {
            return Err(AnimationError::NoLayerBones(args.layer.clone()));
        }
        let mask = mask(world, entity, &args.layer, &bones, &model)?;
        Ok((bones, mask))
    };
    match index {
        Some(index) => {
            let bones = args.bones.map(with_mask).transpose()?;
            let layer = &mut next.layers[index];
            if let Some((bones, mask)) = bones {
                layer.bones = bones;
                layer.mask = mask;
            }
            if let Some(weight) = args.weight {
                layer.weight = weight;
            }
        }
        None => {
            let (bones, mask) = with_mask(args.bones.unwrap_or_default())?;
            let weight = args.weight.unwrap_or(1.0);
            next.layers.push(AnimationLayer {
                name: args.layer,
                bones,
                mask,
                weight,
                step_weights: [weight; 2],
                playback: Playback::layer(),
            });
        }
    }
    let state = state_of(world, &next)?;
    world.insert_component(entity, next);
    Ok(SceneCommandResult::Animation(state))
}

pub(crate) fn stop(
    world: &mut World,
    args: StopAnimationArgs,
) -> Result<SceneCommandResult, SceneError> {
    let (entity, current) = animator(world, args.id)?;
    if !args.crossfade.is_finite() || args.crossfade < 0.0 {
        return Err(AnimationError::InvalidStopCrossfade {
            layer: args.layer,
            crossfade: args.crossfade,
        }
        .into());
    }
    let mut next = current.clone();
    let index = layer_index(&next, &args.layer)?;
    next.layers[index].playback.stop(args.crossfade);
    let state = state_of(world, &next)?;
    world.insert_component(entity, next);
    Ok(SceneCommandResult::Animation(state))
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
