use std::fmt::Write as _;

use crate::{EntityNode, SceneNode};

/// Visits each node with its JSON path in the scene file.
pub(crate) fn visit_nodes<Node, Error>(
    roots: &[Node],
    children: impl Fn(&Node) -> &[Node],
    visit: impl FnMut(&Node, &str) -> Result<(), Error>,
) -> Result<(), Error> {
    visit_nodes_at(roots, "entities", children, visit)
}

pub(crate) fn visit_nodes_at<Node, Error>(
    roots: &[Node],
    prefix: &str,
    children: impl Fn(&Node) -> &[Node],
    mut visit: impl FnMut(&Node, &str) -> Result<(), Error>,
) -> Result<(), Error> {
    let mut path = String::from(prefix);
    let mut levels = vec![(roots.iter().enumerate(), path.len())];

    while let Some((siblings, prefix_length)) = levels.last_mut() {
        path.truncate(*prefix_length);
        let Some((index, node)) = siblings.next() else {
            levels.pop();
            continue;
        };
        write!(&mut path, "[{index}]").expect("writing an entity index to a string cannot fail");
        visit(node, &path)?;

        let children = children(node);
        if !children.is_empty() {
            path.push_str(".children");
            levels.push((children.iter().enumerate(), path.len()));
        }
    }
    Ok(())
}

/// Visits all scene nodes, including model and prefab placements.
pub(crate) fn visit_scene_nodes<Error>(
    nodes: &[SceneNode],
    prefix: &str,
    check: impl FnMut(&SceneNode, &str) -> Result<(), Error>,
) -> Result<(), Error> {
    visit_nodes_at(
        nodes,
        prefix,
        |node| {
            node.as_entity()
                .map_or(&[], |entity| entity.children.as_slice())
        },
        check,
    )
}

/// Visits entity nodes but leaves prefab references for placement checks.
pub(crate) fn visit_scene_entities<Error>(
    nodes: &[SceneNode],
    prefix: &str,
    mut check: impl FnMut(&EntityNode, &str) -> Result<(), Error>,
) -> Result<(), Error> {
    visit_scene_nodes(nodes, prefix, |node, path| {
        if let Some(entity) = node.as_entity() {
            check(entity, path)?;
        }
        Ok(())
    })
}
