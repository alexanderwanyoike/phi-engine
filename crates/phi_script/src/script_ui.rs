use std::collections::HashSet;

use phi_asset::AssetServer;
use phi_core::World;
use phi_scene::{RenderTextures, TextureFileLink};
use phi_ui::{Element, ElementFileProps, ElementId, ElementProps, UiFonts, UiTree, UiTreeError};
use serde_json::{json, Map, Value};

use crate::ui_command_error::UiCommandError;
use crate::wire_ui_create::WireUiCreate;

/// Applies the interface commands of the scripts of one session to the tree, and keeps the
/// elements that they made.
#[derive(Debug, Default)]
pub struct ScriptUi {
    made: HashSet<ElementId>,
}

impl ScriptUi {
    pub fn create(
        &mut self,
        world: &mut World,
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
        let props = resolve_props(world, id, props)?;
        world.resource_or_default::<UiTree>().insert(
            id,
            Element {
                parent,
                owner,
                props,
            },
        )?;
        self.made.insert(id);
        Ok(())
    }

    /// Changes only the given properties of an element.
    pub fn update(
        &mut self,
        world: &mut World,
        id: ElementId,
        changes: Map<String, Value>,
    ) -> Result<(), UiCommandError> {
        let element = world
            .get_resource::<UiTree>()
            .and_then(|tree| tree.get(id))
            .ok_or(UiTreeError::UnknownElement(id))?;
        let current = element
            .props
            .clone()
            .try_map_source(|link| {
                TextureFileLink::from_runtime(
                    link,
                    world.get_resource::<AssetServer>(),
                    world
                        .get_resource::<RenderTextures>()
                        .unwrap_or(&RenderTextures::default()),
                )
            })
            .map_err(|source| UiCommandError::Image {
                id,
                source: Box::new(source),
            })?;
        let props = changed_props(&current, changes)
            .map_err(|source| UiCommandError::Change { id, source })?;
        let props = resolve_props(world, id, props)?;
        world.resource_or_default::<UiTree>().update(id, props)?;
        Ok(())
    }

    /// Removes an element and its children.
    pub fn remove(&mut self, tree: &mut UiTree, id: ElementId) -> Result<(), UiCommandError> {
        tree.remove(id)?;
        // The children went with the element.
        self.made.retain(|&made| tree.get(made).is_some());
        Ok(())
    }

    /// Removes all the elements that the scripts made.
    pub fn remove_all(self, tree: &mut UiTree) {
        for id in self.made {
            // An element is gone already when its parent went first.
            if tree.get(id).is_some() {
                tree.remove(id).expect("the element exists");
            }
        }
    }
}

/// Puts the changes over the JSON of the current properties, so that the changed properties
/// get the same checks as the properties of a new element.
fn changed_props(
    current: &ElementFileProps,
    changes: Map<String, Value>,
) -> Result<ElementFileProps, serde_json::Error> {
    let mut value = serde_json::to_value(current)?;
    if let Some(props) = value.get_mut("props").and_then(Value::as_object_mut) {
        props.extend(changes);
    }
    serde_json::from_value(value)
}

fn resolve_props(
    world: &mut World,
    id: ElementId,
    props: ElementFileProps,
) -> Result<ElementProps, UiCommandError> {
    props
        .check()
        .map_err(|reason| UiTreeError::InvalidProps { id, reason })?;
    if let Some(path) = props.font() {
        world
            .resource_or_default::<UiFonts>()
            .check(path)
            .map_err(|source| UiCommandError::UnknownFont {
                id,
                kind: props.kind(),
                source,
            })?;
    }
    props
        .try_map_source(|source| source.load(world))
        .map_err(|source| UiCommandError::Image {
            id,
            source: Box::new(source.into()),
        })
}
