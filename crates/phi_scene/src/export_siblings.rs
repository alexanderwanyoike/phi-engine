use phi_core::{Entity, Name, Transform3D, World};

use crate::attachment_origin::AttachmentOrigin;
use crate::entity_node::exported_place;
use crate::imported_model_node::ImportedModelNode;
use crate::physics::{validate_attachment_body, BodiesAbove};
use crate::{
    ancestors, descendants, Body, BoneAttachment, CharacterBody, ChildOf, Children, EntityNode,
    ModelInstance, SceneError, SceneNode,
};

pub(crate) fn validate_export_attachments(world: &World) -> Result<(), SceneError> {
    for (entity, child) in world.query::<ChildOf>() {
        if world.get_component::<ImportedModelNode>(entity).is_some() {
            continue;
        }
        let parent = child.parent();
        let Some(imported) = world.get_component::<ImportedModelNode>(parent) else {
            continue;
        };
        if imported.bone_name.is_none()
            || world
                .get_component::<ModelInstance>(imported.model_root)
                .is_none()
            || !ancestors(world, parent).any(|ancestor| ancestor == imported.model_root)
        {
            return Err(SceneError::UnrepresentableAttachmentParent {
                entity: entity.to_u64(),
                parent: parent.to_u64(),
            });
        }
        if world.get_component::<Transform3D>(entity).is_none() {
            return Err(SceneError::AttachmentWithoutTransform(entity.to_u64()));
        }
    }
    Ok(())
}

pub(crate) fn export_siblings(
    world: &World,
    siblings: &[Entity],
    parent: Option<Entity>,
    above: &BodiesAbove,
) -> Result<Vec<SceneNode>, SceneError> {
    let siblings: Vec<_> = siblings
        .iter()
        .copied()
        .filter(|&entity| {
            world.is_alive(entity) && world.get_component::<ImportedModelNode>(entity).is_none()
        })
        .collect();
    let mut nodes = Vec::new();
    let mut attachments = Vec::new();
    for &entity in &siblings {
        nodes.push(SceneNode::from_tree(world, entity, above)?);
        if world.get_component::<ModelInstance>(entity).is_some() {
            attachments.extend(model_attachments(world, entity, &siblings, parent, above)?);
        }
    }
    attachments.sort_by_key(|(index, _)| index.unwrap_or(usize::MAX));
    for (index, node) in attachments {
        nodes.insert(index.unwrap_or(usize::MAX).min(nodes.len()), node);
    }
    Ok(nodes)
}

/// The file puts an attachment next to its model, so the bodies above it are those of the model.
fn model_attachments(
    world: &World,
    root: Entity,
    siblings: &[Entity],
    parent: Option<Entity>,
    above: &BodiesAbove,
) -> Result<Vec<(Option<usize>, SceneNode)>, SceneError> {
    let mut attached = Vec::new();
    for bone in descendants(world, root) {
        let Some(imported) = world.get_component::<ImportedModelNode>(bone) else {
            continue;
        };
        if imported.model_root != root {
            continue;
        }
        let Some(bone_name) = &imported.bone_name else {
            continue;
        };
        for &child in world
            .get_component::<Children>(bone)
            .map_or(&[][..], Children::as_slice)
        {
            if !world.is_alive(child) || world.get_component::<ImportedModelNode>(child).is_some() {
                continue;
            }
            let model_name = attachment_model_name(world, root, siblings)?;
            if !imported.first_name_match {
                return Err(SceneError::AmbiguousExportBone {
                    model: model_name.to_owned(),
                    bone: bone_name.clone(),
                });
            }
            let attachment = BoneAttachment {
                model: model_name.to_owned(),
                bone: bone_name.clone(),
            };
            let node = attached_node(world, child, bone, attachment, above)?;
            let index = world
                .get_component::<AttachmentOrigin>(child)
                .filter(|origin| origin.parent == parent)
                .map(|origin| origin.sibling_index);
            attached.push((index, node));
        }
    }
    Ok(attached)
}

fn attachment_model_name<'a>(
    world: &'a World,
    root: Entity,
    siblings: &[Entity],
) -> Result<&'a str, SceneError> {
    let name = world
        .get_component::<Name>(root)
        .map(|name| name.0.as_str())
        .ok_or(SceneError::UnnamedAttachmentModel(root.to_u64()))?;
    if siblings.iter().copied().any(|sibling| {
        sibling != root
            && world.get_component::<ModelInstance>(sibling).is_some()
            && world
                .get_component::<Name>(sibling)
                .is_some_and(|n| n.0 == name)
    }) {
        return Err(SceneError::AmbiguousAttachmentModel(name.to_owned()));
    }
    Ok(name)
}

fn attached_node(
    world: &World,
    entity: Entity,
    bone: Entity,
    attachment: BoneAttachment,
    above: &BodiesAbove,
) -> Result<SceneNode, SceneError> {
    if world.get_component::<ModelInstance>(entity).is_some() {
        // The file has no body field on a model, so the check of the mount cannot see this body.
        validate_attachment_body(
            &exported_place(world, entity),
            world.get_component::<Body>(entity).is_some(),
            world.get_component::<CharacterBody>(entity).is_some(),
        )?;
        // The file form attaches an entity node, so give a directly attached model a mount.
        let mount = EntityNode {
            bone_attachment: Some(attachment),
            ..EntityNode::default()
        };
        return Ok(mount
            .with_checked_children(world, entity, &[entity], bone, above)?
            .into());
    }
    let mut node = EntityNode::from_entity(world, entity)?;
    if world
        .get_component::<AttachmentOrigin>(entity)
        .is_some_and(|origin| origin.implicit_offset)
        && node.transform3d == Some(Transform3D::default())
    {
        node.transform3d = None;
    }
    node.bone_attachment = Some(attachment);
    let children = world
        .get_component::<Children>(entity)
        .map_or(&[][..], Children::as_slice);
    Ok(node
        .with_checked_children(world, entity, children, entity, above)?
        .into())
}
