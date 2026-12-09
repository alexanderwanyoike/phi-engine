use serde_json::{Map, Value};
use thiserror::Error;

use crate::scene_node::field_path;
use crate::{EntityNode, PrefabInstanceNode};

// The scene reader needs these names before it loads the SDK. The runtime also checks the
// Component prototype, its fields and its optional hooks before it assigns props.
const ENGINE_MEMBERS: &[&str] = &[
    "constructor",
    "__proto__",
    "entity",
    "scene",
    "interfaceElements",
    "ui",
    "transform2d",
    "transform3d",
    "sprite2d",
    "mesh3d",
    "pointLight",
    "spotLight",
    "removeUi",
    "getComponent",
    "destroySelf",
    "log",
    "onStart",
    "onFixedUpdate",
    "onUpdate",
    "onDestroy",
];

#[derive(Debug, Error)]
#[error("{path}: Entity '{entity}', component '{component}' cannot set engine member '{key}'")]
pub(crate) struct ScriptPropError {
    path: String,
    entity: String,
    component: String,
    key: String,
}

fn check_props(
    entity: &str,
    component: &str,
    props: &Map<String, Value>,
    path: &str,
) -> Result<(), ScriptPropError> {
    for key in props.keys() {
        if ENGINE_MEMBERS.contains(&key.as_str()) {
            return Err(ScriptPropError {
                path: field_path(path, key),
                entity: entity.to_owned(),
                component: component.to_owned(),
                key: key.clone(),
            });
        }
    }
    Ok(())
}

pub(crate) fn check_entity_props<Child>(
    entity: &EntityNode<Child>,
    path: &str,
) -> Result<(), ScriptPropError> {
    let name = entity.name.as_deref().unwrap_or("<unnamed>");
    for (index, script) in entity.scripts.iter().enumerate() {
        check_props(
            name,
            &script.component,
            &script.props,
            &field_path(path, &format!("scripts[{index}].props")),
        )?;
    }
    Ok(())
}

pub(crate) fn check_prefab_instance_props(
    instance: &PrefabInstanceNode,
    path: &str,
) -> Result<(), ScriptPropError> {
    let name = instance.name.as_deref().unwrap_or(&instance.prefab);
    for (component, props) in &instance.props {
        check_props(
            name,
            component,
            props,
            &field_path(path, &format!("props.{component}")),
        )?;
    }
    Ok(())
}
