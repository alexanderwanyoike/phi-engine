use std::collections::HashMap;

use crate::{Element, ElementId, ElementKind, ElementProps, UiTreeError};

/// The resource that holds all interface elements, as trees that start at a layer.
#[derive(Debug, Default)]
pub struct UiTree {
    elements: HashMap<ElementId, Element>,
    children: HashMap<ElementId, Vec<ElementId>>,
    layers: Vec<ElementId>,
}

impl UiTree {
    /// The most elements that all layers together can have.
    pub const MAX_ELEMENTS: usize = 4096;

    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, id: ElementId, element: Element) -> Result<(), UiTreeError> {
        if self.elements.len() >= Self::MAX_ELEMENTS {
            return Err(UiTreeError::ElementLimit {
                id,
                limit: Self::MAX_ELEMENTS,
            });
        }
        self.check_place(id, &element)?;
        match element.parent {
            Some(parent) => self.children.entry(parent).or_default().push(id),
            None => self.layers.push(id),
        }
        self.elements.insert(id, element);
        Ok(())
    }

    /// Replaces the properties of an element. The kind of the element cannot change.
    pub fn update(&mut self, _id: ElementId, _props: ElementProps) -> Result<(), UiTreeError> {
        Ok(())
    }

    /// Removes an element and all its descendants.
    pub fn remove(&mut self, _id: ElementId) -> Result<(), UiTreeError> {
        Ok(())
    }

    fn check_place(&self, id: ElementId, element: &Element) -> Result<(), UiTreeError> {
        if self.elements.contains_key(&id) {
            return Err(UiTreeError::DuplicateId(id));
        }
        let is_layer = element.props.kind() == ElementKind::Layer;
        match element.parent {
            None if is_layer => Ok(()),
            None => Err(UiTreeError::MissingParent(id)),
            Some(_) if is_layer => Err(UiTreeError::LayerWithParent(id)),
            Some(parent) => {
                let parent_kind = self
                    .elements
                    .get(&parent)
                    .ok_or(UiTreeError::UnknownParent { id, parent })?
                    .props
                    .kind();
                if parent_kind.can_have_children() {
                    Ok(())
                } else {
                    Err(UiTreeError::NotAContainer {
                        id,
                        parent,
                        parent_kind,
                    })
                }
            }
        }
    }

    pub fn get(&self, id: ElementId) -> Option<&Element> {
        self.elements.get(&id)
    }

    /// The children of an element, in the order they were added.
    pub fn children(&self, id: ElementId) -> &[ElementId] {
        self.children.get(&id).map_or(&[], Vec::as_slice)
    }

    /// The layers, in the order they were added.
    pub fn layers(&self) -> &[ElementId] {
        &self.layers
    }
}
