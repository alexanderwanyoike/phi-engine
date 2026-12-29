use phi_engine::scene::nearest_name;
use serde_json::Value;

use super::error::{hint, RigMakeError};

/// A model node of a prefab file: the indices in the `children` lists from the root, and its name.
/// A node with no name has its JSON path as name.
pub(super) struct ModelNodeAt {
    children: Vec<usize>,
    pub name: String,
}

impl ModelNodeAt {
    /// The JSON path of the node, as the errors of a load give it.
    pub fn path(&self) -> String {
        let children: String = self
            .children
            .iter()
            .map(|index| format!(".children[{index}]"))
            .collect();
        format!("root{children}")
    }

    pub fn node_mut<'a>(&self, prefab: &'a mut Value) -> &'a mut Value {
        let mut node = &mut prefab["root"];
        for &index in &self.children {
            node = &mut node["children"][index];
        }
        node
    }
}

/// The model node with the name `wanted`, or the one model node of the prefab.
pub(super) fn model_node(
    prefab: &Value,
    file: &str,
    wanted: Option<&str>,
) -> Result<ModelNodeAt, RigMakeError> {
    let mut nodes = Vec::new();
    collect(&prefab["root"], &mut Vec::new(), &mut nodes);
    let Some(wanted) = wanted else {
        return match nodes.len() {
            0 => Err(RigMakeError::NoModelNode(file.to_owned())),
            1 => Ok(nodes.remove(0)),
            _ => Err(RigMakeError::ModelNodes {
                prefab: file.to_owned(),
                names: names(&nodes).join(", "),
            }),
        };
    };
    let named: Vec<usize> = (0..nodes.len())
        .filter(|&index| nodes[index].name == wanted)
        .collect();
    match named[..] {
        [index] => Ok(nodes.remove(index)),
        [] => Err(RigMakeError::UnknownNode {
            prefab: file.to_owned(),
            name: wanted.to_owned(),
            hint: hint(nearest_name(wanted, &names(&nodes))),
        }),
        _ => Err(RigMakeError::NodeName {
            prefab: file.to_owned(),
            name: wanted.to_owned(),
            paths: named
                .iter()
                .map(|&index| nodes[index].path())
                .collect::<Vec<_>>()
                .join(", "),
        }),
    }
}

fn names(nodes: &[ModelNodeAt]) -> Vec<&str> {
    nodes.iter().map(|node| node.name.as_str()).collect()
}

fn collect(node: &Value, children: &mut Vec<usize>, nodes: &mut Vec<ModelNodeAt>) {
    if node.get("model").is_some() {
        let mut found = ModelNodeAt {
            children: children.clone(),
            name: String::new(),
        };
        found.name = match node.get("name").and_then(Value::as_str) {
            Some(name) if !name.is_empty() => name.to_owned(),
            _ => found.path(),
        };
        nodes.push(found);
    }
    let Some(list) = node.get("children").and_then(Value::as_array) else {
        return;
    };
    for (index, child) in list.iter().enumerate() {
        children.push(index);
        collect(child, children, nodes);
        children.pop();
    }
}
