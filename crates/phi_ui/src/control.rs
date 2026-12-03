use crate::{ElementProps, UiEventKind, UiValue};

/// What the player can do with an element that can take the focus, with its value in this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Control {
    Button,
    Toggle { value: bool },
}

impl Control {
    /// The control of an element, or `None` for an element that cannot take the focus now.
    pub(crate) fn of(props: &ElementProps) -> Option<Self> {
        match props {
            ElementProps::Button(button) if !button.disabled => Some(Self::Button),
            ElementProps::Toggle(toggle) => Some(Self::Toggle {
                value: toggle.value,
            }),
            _ => None,
        }
    }

    /// The event of the accept action or of a click on the control.
    pub(crate) fn activate(self) -> UiEventKind {
        match self {
            Self::Button => UiEventKind::Press,
            Self::Toggle { value } => UiEventKind::Change {
                value: UiValue::Bool(!value),
            },
        }
    }
}
