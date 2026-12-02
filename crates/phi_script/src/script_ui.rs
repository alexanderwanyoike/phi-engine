use phi_ui::{Element, ElementId, ElementProps, UiTree, UiTreeError};
use serde_json::{json, Map, Value};

use crate::ui_command_error::UiCommandError;
use crate::wire_ui_create::WireUiCreate;

/// Applies the interface commands of the scripts of one session to the tree.
#[derive(Debug, Default)]
pub struct ScriptUi;

impl ScriptUi {
    pub fn create(
        &mut self,
        tree: &mut UiTree,
        command: WireUiCreate,
    ) -> Result<(), UiCommandError> {
        let WireUiCreate {
            id,
            parent,
            owner,
            kind,
            props,
        } = command;
        let props = serde_json::from_value(json!({ "kind": kind, "props": props }))
            .map_err(|source| UiCommandError::Create { id, source })?;
        tree.insert(
            id,
            Element {
                parent,
                owner,
                props,
            },
        )?;
        Ok(())
    }

    /// Changes only the given properties of an element.
    pub fn update(
        &mut self,
        tree: &mut UiTree,
        id: ElementId,
        changes: Map<String, Value>,
    ) -> Result<(), UiCommandError> {
        let element = tree.get(id).ok_or(UiTreeError::UnknownElement(id))?;
        let props = changed_props(&element.props, changes)
            .map_err(|source| UiCommandError::Change { id, source })?;
        tree.update(id, props)?;
        Ok(())
    }

    /// Removes an element and its children.
    pub fn remove(&mut self, tree: &mut UiTree, id: ElementId) -> Result<(), UiCommandError> {
        tree.remove(id)?;
        Ok(())
    }
}

/// Puts the changes over the JSON of the current properties, so that the changed properties
/// get the same checks as the properties of a new element.
fn changed_props(
    current: &ElementProps,
    changes: Map<String, Value>,
) -> Result<ElementProps, serde_json::Error> {
    let mut value = serde_json::to_value(current)?;
    if let Some(props) = value.get_mut("props").and_then(Value::as_object_mut) {
        props.extend(changes);
    }
    serde_json::from_value(value)
}
