use phi_core::{Entity, Transform3D, World};
use thiserror::Error;

use crate::attachment_origin::AttachmentOrigin;
use crate::model_placement_node::model_placement_nodes;
use crate::prepared_models::PreparedModels;
use crate::{descendants, set_parent, ChildOf, KeepTransform, SceneNode};

/// An attachment reference that cannot resolve in its scene or prefab.
#[derive(Debug, Error)]
pub enum BoneAttachmentError {
    #[error("{path}.model: no sibling model named {model}")]
    MissingModel { path: String, model: String },
    #[error("{path}.model: more than one sibling model named {model}")]
    AmbiguousModel { path: String, model: String },
    #[error("{path}.bone: model {model} has no node named {bone}")]
    MissingBone {
        path: String,
        model: String,
        bone: String,
    },
}

struct SourceNode<'a> {
    node: &'a SceneNode,
    path: String,
    parent: Option<usize>,
    sibling_index: usize,
}

struct AttachmentLink {
    mount: usize,
    model: usize,
    bone: usize,
    sibling_index: usize,
}

#[derive(Default)]
pub(crate) struct PreparedAttachments(Vec<AttachmentLink>);

impl PreparedAttachments {
    pub(crate) fn for_scene(
        nodes: &[SceneNode],
        models: &PreparedModels,
    ) -> Result<Self, BoneAttachmentError> {
        Self::resolve(
            nodes
                .iter()
                .enumerate()
                .map(|(index, node)| SourceNode {
                    node,
                    path: format!("entities[{index}]"),
                    parent: None,
                    sibling_index: index,
                })
                .rev()
                .collect(),
            models,
        )
    }

    pub(crate) fn for_prefab(
        root: &SceneNode,
        models: &PreparedModels,
    ) -> Result<Self, BoneAttachmentError> {
        Self::resolve(
            vec![SourceNode {
                node: root,
                path: "root".to_owned(),
                parent: None,
                sibling_index: 0,
            }],
            models,
        )
    }

    fn resolve(
        mut pending: Vec<SourceNode<'_>>,
        models: &PreparedModels,
    ) -> Result<Self, BoneAttachmentError> {
        let mut nodes = Vec::new();
        while let Some(source) = pending.pop() {
            if let Some(entity) = source.node.as_entity() {
                let parent = Some(nodes.len());
                pending.extend(
                    entity
                        .children
                        .iter()
                        .enumerate()
                        .rev()
                        .map(|(index, node)| SourceNode {
                            node,
                            path: format!("{}.children[{index}]", source.path),
                            parent,
                            sibling_index: index,
                        }),
                );
            }
            nodes.push(source);
        }

        let mut links = Vec::new();
        for (mount, source) in nodes.iter().enumerate() {
            let Some(attachment) = source
                .node
                .as_entity()
                .and_then(|entity| entity.bone_attachment.as_ref())
            else {
                continue;
            };
            let path = format!("{}.bone_attachment", source.path);
            let mut siblings = nodes.iter().enumerate().filter_map(|(index, sibling)| {
                let model = sibling.node.as_model()?;
                (sibling.parent == source.parent
                    && model.name.as_deref() == Some(attachment.model.as_str()))
                .then_some((index, model))
            });
            let Some((model, instance)) = siblings.next() else {
                return Err(BoneAttachmentError::MissingModel {
                    path,
                    model: attachment.model.clone(),
                });
            };
            if siblings.next().is_some() {
                return Err(BoneAttachmentError::AmbiguousModel {
                    path,
                    model: attachment.model.clone(),
                });
            }
            let bone = model_placement_nodes(models.get(&instance.model), instance, None)
                .iter()
                .position(|node| {
                    node.source_node && node.name.as_deref() == Some(attachment.bone.as_str())
                })
                .ok_or_else(|| BoneAttachmentError::MissingBone {
                    path,
                    model: attachment.model.clone(),
                    bone: attachment.bone.clone(),
                })?;
            links.push(AttachmentLink {
                mount,
                model,
                bone,
                sibling_index: source.sibling_index,
            });
        }
        Ok(Self(links))
    }

    pub(crate) fn expanded_pairs<'a>(
        &'a self,
        starts: &'a [usize],
    ) -> impl Iterator<Item = (usize, usize)> + 'a {
        self.0
            .iter()
            .map(|link| (starts[link.mount], starts[link.model] + link.bone))
    }

    pub(crate) fn attach(
        &self,
        world: &mut World,
        starts: &[usize],
        spawned: Vec<Entity>,
        parent: Option<Entity>,
    ) -> Vec<Entity> {
        if self.0.is_empty() {
            return spawned;
        }
        for link in &self.0 {
            let mount = starts[link.mount];
            let bone = starts[link.model] + link.bone;
            let origin = AttachmentOrigin {
                parent: world
                    .get_component::<ChildOf>(spawned[mount])
                    .map(ChildOf::parent),
                sibling_index: link.sibling_index,
                implicit_offset: world.get_component::<Transform3D>(spawned[mount]).is_none(),
            };
            set_parent(
                world,
                spawned[mount],
                Some(spawned[bone]),
                KeepTransform::Local,
            )
            .expect("a prepared attachment is under a node of its distinct sibling");
            if origin.implicit_offset {
                world.insert_component(spawned[mount], Transform3D::default());
            }
            world.insert_component(spawned[mount], origin);
        }
        spawned
            .iter()
            .copied()
            .filter(|&entity| world.get_component::<ChildOf>(entity).map(ChildOf::parent) == parent)
            .flat_map(|root| std::iter::once(root).chain(descendants(world, root)))
            .collect()
    }
}
