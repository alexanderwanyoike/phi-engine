use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::same_layout::same_layout;
use crate::{Element, ElementId, ElementKind, ElementProps, LayerProps, UiTreeError};

// One counter for all trees, so that a new tree never has the revision of an earlier tree,
// and a layout of the earlier tree is never kept for it.
static NEXT_REVISION: AtomicU64 = AtomicU64::new(0);

fn next_revision() -> u64 {
    NEXT_REVISION.fetch_add(1, Ordering::Relaxed)
}

/// The resource that holds all interface elements, as trees that start at a layer.
#[derive(Debug)]
pub struct UiTree {
    elements: HashMap<ElementId, Element>,
    children: HashMap<ElementId, Vec<ElementId>>,
    layers: Vec<ElementId>,
    revision: u64,
    layout_revision: u64,
}

impl UiTree {
    /// The most elements that all layers together can have.
    pub const MAX_ELEMENTS: usize = 4096;

    pub fn new() -> Self {
        Self {
            elements: HashMap::new(),
            children: HashMap::new(),
            layers: Vec::new(),
            revision: next_revision(),
            layout_revision: next_revision(),
        }
    }

    pub fn insert(&mut self, id: ElementId, element: Element) -> Result<(), UiTreeError> {
        self.check_place(id, &element)?;
        check_props(id, &element.props)?;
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
        self.mark_layout_changed();
        Ok(())
    }

    /// Replaces the properties of an element. The kind of the element cannot change.
    pub fn update(&mut self, id: ElementId, props: ElementProps) -> Result<(), UiTreeError> {
        let element = self
            .elements
            .get_mut(&id)
            .ok_or(UiTreeError::UnknownElement(id))?;
        check_props(id, &props)?;
        let (from, to) = (element.props.kind(), props.kind());
        if from != to {
            return Err(UiTreeError::KindChange { id, from, to });
        }
        let keeps_layout = same_layout(&element.props, &props);
        element.props = props;
        if keeps_layout {
            self.revision = next_revision();
        } else {
            self.mark_layout_changed();
        }
        Ok(())
    }

    /// Removes an element and all its descendants.
    pub fn remove(&mut self, id: ElementId) -> Result<(), UiTreeError> {
        let element = self
            .elements
            .get(&id)
            .ok_or(UiTreeError::UnknownElement(id))?;
        let siblings = match element.parent {
            Some(parent) => self.children.get_mut(&parent),
            None => Some(&mut self.layers),
        };
        if let Some(siblings) = siblings {
            siblings.retain(|&sibling| sibling != id);
        }

        let mut doomed = vec![id];
        while let Some(next) = doomed.pop() {
            self.elements.remove(&next);
            doomed.extend(self.children.remove(&next).unwrap_or_default());
        }
        self.mark_layout_changed();
        Ok(())
    }

    /// A number that changes with each change to the tree. No two trees have the same revision.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// A number that changes with each change to the tree that can change the size or the
    /// place of an element. No two trees have the same layout revision.
    pub fn layout_revision(&self) -> u64 {
        self.layout_revision
    }

    fn mark_layout_changed(&mut self) {
        self.revision = next_revision();
        self.layout_revision = self.revision;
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
                let parent_element = self
                    .elements
                    .get(&parent)
                    .ok_or(UiTreeError::UnknownParent { id, parent })?;
                let parent_kind = parent_element.props.kind();
                if parent_element.owner != element.owner {
                    Err(UiTreeError::OtherOwner { id, parent })
                } else if parent_kind.can_have_children() {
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

    /// A visible modal layer keeps the focus.
    pub fn has_visible_modal(&self) -> bool {
        self.layers().any(|(_, props)| props.modal && props.visible)
    }

    /// The layer at the root of the tree of an element.
    pub(crate) fn layer_of(&self, mut id: ElementId) -> Option<ElementId> {
        while let Some(parent) = self.get(id)?.parent {
            id = parent;
        }
        Some(id)
    }

    /// The children of an element, in the order they were added.
    pub fn children(&self, id: ElementId) -> &[ElementId] {
        self.children.get(&id).map_or(&[], Vec::as_slice)
    }

    /// The layers with their properties, in the order they were added.
    pub fn layers(&self) -> impl Iterator<Item = (ElementId, &LayerProps)> {
        self.layers
            .iter()
            .filter_map(|&id| match &self.elements.get(&id)?.props {
                ElementProps::Layer(props) => Some((id, props)),
                _ => None,
            })
    }
}

fn check_props(id: ElementId, props: &ElementProps) -> Result<(), UiTreeError> {
    props
        .check()
        .map_err(|reason| UiTreeError::InvalidProps { id, reason })
}

impl Default for UiTree {
    fn default() -> Self {
        Self::new()
    }
}
