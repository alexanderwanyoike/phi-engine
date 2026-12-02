use crate::ElementId;

/// An element whose colours have less contrast than WCAG requires.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContrastIssue {
    pub element: ElementId,
    pub ratio: f32,
    pub minimum: f32,
}
