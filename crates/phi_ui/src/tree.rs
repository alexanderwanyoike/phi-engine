use std::collections::HashMap;

use crate::{Element, ElementId, UiTreeError};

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
        match element.parent {
            Some(parent) => self.children.entry(parent).or_default().push(id),
            None => self.layers.push(id),
        }
        self.elements.insert(id, element);
        Ok(())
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
